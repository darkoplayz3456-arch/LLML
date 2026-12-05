// parser.rs — recursive-descent parser for LLML
use crate::ast::{BinOp, Expr, Stmt, UnOp};
use crate::lexer::{T, Tok};

type PResult<T> = Result<T, String>;

/// Words that can never be used as variable / function / parameter names.
/// (`a` and `an` are NOT reserved — 'is a number' is resolved contextually.)
pub const RESERVED: &[&str] = &[
        "set", "to", "if", "then", "else", "otherwise", "end", "repeat", "times",
        "while", "define", "with", "give", "return", "attempt", "recover", "as",
        "use", "break", "continue", "stop", "raise", "true", "false", "nothing",
        "from", "in", "step", "by", "and", "or", "not", "is", "note", "function",
        "increase", "decrease", "plus", "minus", "divided", "mod", "modulo",
        "greater", "less", "than", "least", "most", "equal", "contains",
];

const TYPE_NAMES: &[&str] = &[
    "number", "string", "boolean", "bool", "list", "map", "nothing",
    "function", "module", "tensor", "model",
];

const STMT_STARTERS: &[&str] = &[
    "set", "increase", "decrease", "say", "write", "if", "repeat", "define",
    "give", "return", "attempt", "raise", "use", "break", "continue", "stop",
    "end", "otherwise", "else", "recover",
];

pub struct Parser {
    toks: Vec<T>,
    pos: usize,
    loop_depth: usize,
    fn_depth: usize,
    /// suppress `times` as the multiply operator (inside `repeat N times`)
    no_times: bool,
}

pub fn parse(toks: Vec<T>) -> PResult<Vec<Stmt>> {
    let mut p = Parser { toks, pos: 0, loop_depth: 0, fn_depth: 0, no_times: false };
    p.parse_block_until(&[], "program")
}

impl Parser {
    // ----- token plumbing -----

    fn peek(&self) -> &T {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn next(&mut self) -> T {
        let t = self.peek().clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn line(&self) -> usize {
        self.peek().line
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek().tok, Tok::Eof)
    }

    fn kw(&self, s: &str) -> bool {
        matches!(&self.peek().tok, Tok::Ident(w) if w == s)
    }

    fn kw2(&self, a: &str, b: &str) -> bool {
        self.kw(a)
            && matches!(self.toks.get(self.pos + 1), Some(T { tok: Tok::Ident(w), .. }) if w == b)
    }

    fn eat_kw(&mut self, s: &str) -> bool {
        if self.kw(s) {
            self.next();
            true
        } else {
            false
        }
    }

    fn got_desc(&self) -> String {
        match &self.peek().tok {
            Tok::Eof => " but reached end of input".into(),
            Tok::Ident(w) => format!(" but found the word '{}'", w),
            Tok::Str(_) => " but found a string".into(),
            Tok::Num(_) => " but found a number".into(),
            t => format!(" but found '{}'", tok_sym(t)),
        }
    }

    fn err_here(&self, msg: &str) -> String {
        format!("line {}: {}", self.line(), msg)
    }

    fn expect_kw(&mut self, s: &str, ctx: &str) -> PResult<()> {
        if self.eat_kw(s) {
            Ok(())
        } else {
            Err(self.err_here(&format!("expected '{}' {}{}", s, ctx, self.got_desc())))
        }
    }

    fn expect_tok(&mut self, t: Tok, what: &str) -> PResult<()> {
        if self.peek().tok == t {
            self.next();
            Ok(())
        } else {
            Err(self.err_here(&format!("expected {}{}", what, self.got_desc())))
        }
    }

    /// An identifier that must not be a reserved word.
    fn ident_name(&mut self, what: &str) -> PResult<String> {
        match &self.peek().tok {
            Tok::Ident(w) => {
                if RESERVED.contains(&w.as_str()) {
                    Err(self.err_here(&format!("'{}' is a reserved word — it cannot be used as {}", w, what)))
                } else {
                    let w = w.clone();
                    self.next();
                    Ok(w)
                }
            }
            _ => Err(self.err_here(&format!("expected {}{}", what, self.got_desc()))),
        }
    }

    /// Any identifier (used after '.' and as map keys — reserved words allowed there).
    fn ident_any(&mut self, what: &str) -> PResult<String> {
        match &self.peek().tok {
            Tok::Ident(w) => {
                let w = w.clone();
                self.next();
                Ok(w)
            }
            _ => Err(self.err_here(&format!("expected {}{}", what, self.got_desc()))),
        }
    }

    // ----- statements -----

    fn parse_block_until(&mut self, stops: &[&str], ctx: &str) -> PResult<Vec<Stmt>> {
        let mut out = vec![];
        loop {
            if self.at_eof() {
                if stops.is_empty() {
                    return Ok(out);
                }
                return Err(format!(
                    "line {}: reached end of input while parsing a {} — is an 'end ...' missing?",
                    self.line(),
                    ctx
                ));
            }
            if stops.iter().any(|s| self.kw(s)) {
                return Ok(out);
            }
            out.push(self.parse_stmt()?);
        }
    }

    fn expect_end(&mut self, expected: &str) -> PResult<()> {
        if self.at_eof() {
            return Err(format!(
                "line {}: reached end of input — missing 'end {}'",
                self.line(),
                expected
            ));
        }
        self.expect_kw("end", &format!("to close the {} block", expected))?;
        if let Tok::Ident(w) = &self.peek().tok {
            if w == expected {
                self.next();
            } else {
                return Err(self.err_here(&format!("expected 'end {}' but found 'end {}'", expected, w)));
            }
        }
        Ok(())
    }

    fn parse_stmt(&mut self) -> PResult<Stmt> {
        let line = self.line();
        match &self.peek().tok {
            Tok::Ident(w) => {
                let w = w.clone();
                match w.as_str() {
                    "set" => self.parse_set(),
                    "increase" => self.parse_incdec(true),
                    "decrease" => self.parse_incdec(false),
                    "say" | "write" => {
                        let newline = w == "say";
                        self.next();
                        let mut exprs = vec![self.parse_expr()?];
                        while self.peek().tok == Tok::Comma {
                            self.next();
                            exprs.push(self.parse_expr()?);
                        }
                        Ok(Stmt::Say { exprs, newline, line })
                    }
                    "if" => self.parse_if(),
                    "repeat" => self.parse_repeat(),
                    "define" => self.parse_define(),
                    "give" | "return" => self.parse_give(),
                    "attempt" => self.parse_attempt(),
                    "raise" => {
                        self.next();
                        let expr = self.parse_expr()?;
                        Ok(Stmt::Raise { expr, line })
                    }
                    "use" => {
                        self.next();
                        let mut modules = vec![self.ident_name("a module name after 'use'")?];
                        while self.peek().tok == Tok::Comma {
                            self.next();
                            modules.push(self.ident_name("a module name after ','")?);
                        }
                        Ok(Stmt::Use { modules, line })
                    }
                    "break" => {
                        if self.loop_depth == 0 {
                            return Err(self.err_here("'break' can only be used inside a loop"));
                        }
                        self.next();
                        Ok(Stmt::Break(line))
                    }
                    "continue" => {
                        if self.loop_depth == 0 {
                            return Err(self.err_here("'continue' can only be used inside a loop"));
                        }
                        self.next();
                        Ok(Stmt::Continue(line))
                    }
                    "stop" => {
                        self.next();
                        Ok(Stmt::Stop(line))
                    }
                    _ => self.parse_bare_expr_stmt(),
                }
            }
            Tok::Eof => Err(self.err_here("expected a statement")),
            _ => Err(self.err_here(
                "expected a statement — start a line with a keyword like set, if, repeat, define, say, attempt",
            )),
        }
    }

    fn parse_bare_expr_stmt(&mut self) -> PResult<Stmt> {
        let line = self.line();
        let e = self.parse_expr()?;
        if !matches!(e, Expr::Call { .. }) {
            return Err(format!(
                "line {}: this line has no effect — to store a value use 'set x to ...', to call a function write 'name(arguments)'",
                line
            ));
        }
        Ok(Stmt::ExprStmt { expr: e, line })
    }

    fn parse_set(&mut self) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // 'set'
        if matches!(self.peek().tok, Tok::Ident(_))
            && self.toks.get(self.pos + 1).map(|t| t.tok == Tok::Eq).unwrap_or(false)
        {
            return Err(format!("line {}: assignments use 'set x to value', not '='", line));
        }
        let target = self.parse_expr()?;
        if !matches!(target, Expr::Var(..) | Expr::Index { .. } | Expr::Field { .. }) {
            return Err(format!(
                "line {}: invalid assignment target — write 'set name to value', 'set list[i] to value' or 'set map.key to value'",
                line
            ));
        }
        if self.peek().tok == Tok::Eq {
            return Err(format!("line {}: assignments use 'set x to value', not '='", line));
        }
        self.expect_kw("to", "in a set statement")?;
        let value = self.parse_expr()?;
        Ok(Stmt::Set { target, value, line })
    }

    fn parse_incdec(&mut self, inc: bool) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // increase / decrease
        let target = self.parse_expr()?;
        if !matches!(target, Expr::Var(..) | Expr::Index { .. } | Expr::Field { .. }) {
            return Err(format!(
                "line {}: invalid target for increase/decrease — use a variable, list item or map key",
                line
            ));
        }
        self.expect_kw("by", "in an increase/decrease statement")?;
        let amount = self.parse_expr()?;
        Ok(Stmt::IncDec { target, amount, inc, line })
    }

    fn parse_give(&mut self) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // give / return
        if self.fn_depth == 0 {
            return Err(format!("line {}: 'give' can only be used inside a function", line));
        }
        let at_stop = self.at_eof()
            || self.kw("end")
            || matches!(&self.peek().tok, Tok::Ident(w) if STMT_STARTERS.contains(&w.as_str()));
        if at_stop {
            return Ok(Stmt::Give { expr: None, line });
        }
        let expr = self.parse_expr()?;
        Ok(Stmt::Give { expr: Some(expr), line })
    }

    fn parse_if(&mut self) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // 'if'
        let mut branches: Vec<(Expr, Vec<Stmt>)> = vec![];
        let mut else_body: Option<Vec<Stmt>> = None;
        loop {
            let cond = self.parse_expr()?;
            self.expect_kw("then", "in an if statement")?;
            let body = self.parse_block_until(&["else", "otherwise", "end"], "if block")?;
            branches.push((cond, body));
            if self.eat_kw("else") {
                if self.eat_kw("if") {
                    continue; // else if — another branch
                }
                else_body = Some(self.parse_block_until(&["end"], "otherwise block")?);
                self.expect_end("if")?;
                break;
            }
            if self.eat_kw("otherwise") {
                else_body = Some(self.parse_block_until(&["end"], "otherwise block")?);
                self.expect_end("if")?;
                break;
            }
            self.expect_end("if")?;
            break;
        }
        Ok(Stmt::If { branches, else_body, line })
    }

    fn parse_repeat(&mut self) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // 'repeat'
        let stmt;
        if self.eat_kw("with") {
            let var = self.ident_name("a loop variable after 'repeat with'")?;
            if self.eat_kw("from") {
                let from = self.parse_expr()?;
                self.expect_kw("to", "in 'repeat with i from ... to ...'")?;
                let to = self.parse_expr()?;
                let step = if self.eat_kw("step") { Some(self.parse_expr()?) } else { None };
                self.loop_depth += 1;
                let body = self.parse_block_until(&["end"], "repeat block");
                self.loop_depth -= 1;
                stmt = Stmt::RepeatRange { var, from, to, step, body: body?, line };
            } else if self.eat_kw("in") {
                let iter = self.parse_expr()?;
                self.loop_depth += 1;
                let body = self.parse_block_until(&["end"], "repeat block");
                self.loop_depth -= 1;
                stmt = Stmt::RepeatIn { var, iter, body: body?, line };
            } else {
                return Err(self.err_here("expected 'from' or 'in' after 'repeat with i'"));
            }
        } else if self.eat_kw("while") {
            let cond = self.parse_expr()?;
            self.loop_depth += 1;
            let body = self.parse_block_until(&["end"], "repeat while block");
            self.loop_depth -= 1;
            stmt = Stmt::RepeatWhile { cond, body: body?, line };
        } else {
            let saved = self.no_times;
            self.no_times = true;
            let count = self.parse_expr();
            self.no_times = saved;
            let count = count?;
            self.expect_kw("times", "in 'repeat N times'")?;
            self.loop_depth += 1;
            let body = self.parse_block_until(&["end"], "repeat block");
            self.loop_depth -= 1;
            stmt = Stmt::RepeatTimes { count, body: body?, line };
        }
        self.expect_end("repeat")?;
        Ok(stmt)
    }

    fn parse_define(&mut self) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // 'define'
        let name = self.ident_name("a function name after 'define'")?;
        let mut params = vec![];
        if self.eat_kw("with") {
            params.push(self.ident_name("a parameter after 'with'")?);
            while self.eat_kw("and") {
                params.push(self.ident_name("a parameter after 'and'")?);
            }
        }
        self.expect_tok(Tok::Colon, "':' after the define signature (write 'define name with a and b:')")?;
        self.fn_depth += 1;
        let body = self.parse_block_until(&["end"], "function body");
        self.fn_depth -= 1;
        let body = body?;
        self.expect_end("function")?;
        Ok(Stmt::Define { name, params, body, line })
    }

    fn parse_attempt(&mut self) -> PResult<Stmt> {
        let line = self.line();
        self.next(); // 'attempt'
        let body = self.parse_block_until(&["recover"], "attempt block")?;
        self.expect_kw("recover", "to handle errors after an attempt block")?;
        self.expect_kw("as", "in 'recover as err'")?;
        let err_name = self.ident_name("a name for the error after 'as'")?;
        let recover = self.parse_block_until(&["end"], "recover block")?;
        self.expect_end("attempt")?;
        Ok(Stmt::Attempt { body, err_name, recover, line })
    }

    // ----- expressions (precedence climbing) -----

    fn parse_expr(&mut self) -> PResult<Expr> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> PResult<Expr> {
        let mut l = self.parse_and()?;
        while self.kw("or") {
            let line = self.line();
            self.next();
            let r = self.parse_and()?;
            l = Expr::Binary { op: BinOp::Or, left: Box::new(l), right: Box::new(r), line };
        }
        Ok(l)
    }

    fn parse_and(&mut self) -> PResult<Expr> {
        let mut l = self.parse_not()?;
        while self.kw("and") {
            let line = self.line();
            self.next();
            let r = self.parse_not()?;
            l = Expr::Binary { op: BinOp::And, left: Box::new(l), right: Box::new(r), line };
        }
        Ok(l)
    }

    fn parse_not(&mut self) -> PResult<Expr> {
        if self.kw("not") {
            let line = self.line();
            self.next();
            let e = self.parse_not()?;
            return Ok(Expr::Unary { op: UnOp::Not, expr: Box::new(e), line });
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> PResult<Expr> {
        let mut l = self.parse_add()?;
        loop {
            let line = self.line();
            let sym_op = match &self.peek().tok {
                Tok::Lt => Some(BinOp::Lt),
                Tok::Gt => Some(BinOp::Gt),
                Tok::Le => Some(BinOp::Le),
                Tok::Ge => Some(BinOp::Ge),
                Tok::EqEq | Tok::Eq => Some(BinOp::Eq),
                Tok::Neq => Some(BinOp::Neq),
                _ => None,
            };
            if let Some(op) = sym_op {
                self.next();
                let r = self.parse_add()?;
                l = Expr::Binary { op, left: Box::new(l), right: Box::new(r), line };
                continue;
            }
            if self.kw("in") {
                self.next();
                let r = self.parse_add()?;
                l = Expr::Binary { op: BinOp::In, left: Box::new(l), right: Box::new(r), line };
                continue;
            }
            if self.kw("contains") {
                self.next();
                let r = self.parse_add()?;
                l = Expr::Binary { op: BinOp::In, left: Box::new(r), right: Box::new(l), line };
                continue;
            }
            if self.kw("is") {
                l = self.parse_is_tail(l)?;
                continue;
            }
            break;
        }
        Ok(l)
    }

    fn parse_is_tail(&mut self, l: Expr) -> PResult<Expr> {
        let line = self.line();
        self.next(); // 'is'
        let neg = self.eat_kw("not");
        // 'is a number' — only when 'a'/'an' is followed by a real type word;
        // otherwise 'a' is just a variable: 'x is a' compares x with the variable a.
        let type_check = (self.kw("a") || self.kw("an"))
            && matches!(
                self.toks.get(self.pos + 1),
                Some(T { tok: Tok::Ident(w), .. }) if TYPE_NAMES.contains(&w.as_str())
            );
        if type_check {
            self.next();
            let ty = self.ident_any("a type name after 'is a'")?;
            if !TYPE_NAMES.contains(&ty.as_str()) {
                return Err(format!(
                    "line {}: unknown type '{}' — use one of: {}",
                    line,
                    ty,
                    TYPE_NAMES.join(", ")
                ));
            }
            let ty = if ty == "bool" { "boolean".to_string() } else { ty };
            let e = Expr::TypeIs { expr: Box::new(l), ty, line };
            return Ok(if neg {
                Expr::Unary { op: UnOp::Not, expr: Box::new(e), line }
            } else {
                e
            });
        }
        let mut op = if self.kw("greater") {
            self.next();
            self.expect_kw("than", "after 'is greater'")?;
            BinOp::Gt
        } else if self.kw("less") {
            self.next();
            self.expect_kw("than", "after 'is less'")?;
            BinOp::Lt
        } else if self.kw("at") {
            self.next();
            if self.eat_kw("least") {
                BinOp::Ge
            } else if self.eat_kw("most") {
                BinOp::Le
            } else {
                return Err(self.err_here("expected 'least' or 'most' after 'is at'"));
            }
        } else if self.kw("equal") {
            self.next();
            self.expect_kw("to", "after 'is equal'")?;
            BinOp::Eq
        } else {
            BinOp::Eq // plain 'is' = equality
        };
        let r = self.parse_add()?;
        if neg {
            if op == BinOp::Eq {
                op = BinOp::Neq;
                return Ok(Expr::Binary { op, left: Box::new(l), right: Box::new(r), line });
            }
            let b = Expr::Binary { op, left: Box::new(l), right: Box::new(r), line };
            return Ok(Expr::Unary { op: UnOp::Not, expr: Box::new(b), line });
        }
        Ok(Expr::Binary { op, left: Box::new(l), right: Box::new(r), line })
    }

    fn parse_add(&mut self) -> PResult<Expr> {
        let mut l = self.parse_mul()?;
        loop {
            let line = self.line();
            let op = match &self.peek().tok {
                Tok::Plus => Some(BinOp::Add),
                Tok::Minus => Some(BinOp::Sub),
                Tok::Ident(w) => match w.as_str() {
                    "plus" => Some(BinOp::Add),
                    "minus" => Some(BinOp::Sub),
                    _ => None,
                },
                _ => None,
            };
            match op {
                Some(op) => {
                    self.next();
                    let r = self.parse_mul()?;
                    l = Expr::Binary { op, left: Box::new(l), right: Box::new(r), line };
                }
                None => break,
            }
        }
        Ok(l)
    }

    fn parse_mul(&mut self) -> PResult<Expr> {
        let mut l = self.parse_unary()?;
        loop {
            let line = self.line();
            let (op, divided_by): (Option<BinOp>, bool) = if self.kw2("divided", "by") {
                (Some(BinOp::Div), true)
            } else {
                (
                    match &self.peek().tok {
                        Tok::Star => Some(BinOp::Mul),
                        Tok::Slash => Some(BinOp::Div),
                        Tok::Percent => Some(BinOp::Mod),
                        Tok::Ident(w) => match w.as_str() {
                            "times" if !self.no_times => Some(BinOp::Mul),
                            "mod" | "modulo" => Some(BinOp::Mod),
                            _ => None,
                        },
                        _ => None,
                    },
                    false,
                )
            };
            match op {
                Some(op) => {
                    if divided_by {
                        self.next();
                        self.next();
                    } else {
                        self.next();
                    }
                    let r = self.parse_unary()?;
                    l = Expr::Binary { op, left: Box::new(l), right: Box::new(r), line };
                }
                None => break,
            }
        }
        Ok(l)
    }

    fn parse_unary(&mut self) -> PResult<Expr> {
        if self.peek().tok == Tok::Minus {
            let line = self.line();
            self.next();
            let e = self.parse_unary()?;
            return Ok(Expr::Unary { op: UnOp::Neg, expr: Box::new(e), line });
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> PResult<Expr> {
        let mut e = self.parse_primary()?;
        loop {
            match &self.peek().tok {
                Tok::LParen => {
                    let line = self.line();
                    self.next();
                    let mut args = vec![];
                    if self.peek().tok != Tok::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek().tok == Tok::Comma {
                                self.next();
                                if self.peek().tok == Tok::RParen {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_tok(Tok::RParen, "')' to close the argument list")?;
                    e = Expr::Call { callee: Box::new(e), args, line };
                }
                Tok::LBrack => {
                    let line = self.line();
                    self.next();
                    let idx = self.parse_expr()?;
                    self.expect_tok(Tok::RBrack, "']' to close the index")?;
                    e = Expr::Index { obj: Box::new(e), idx: Box::new(idx), line };
                }
                Tok::Dot => {
                    let line = self.line();
                    self.next();
                    let name = self.ident_any("a name after '.'")?;
                    e = Expr::Field { obj: Box::new(e), name, line };
                }
                _ => break,
            }
        }
        Ok(e)
    }

    fn parse_primary(&mut self) -> PResult<Expr> {
        let t = self.peek().clone();
        match t.tok {
            Tok::Num(x) => {
                self.next();
                Ok(Expr::Num(x))
            }
            Tok::Str(s) => {
                self.next();
                Ok(Expr::Str(s))
            }
            Tok::LParen => {
                self.next();
                let e = self.parse_expr()?;
                self.expect_tok(Tok::RParen, "')' to close the parentheses")?;
                Ok(e)
            }
            Tok::LBrack => {
                self.next();
                let mut items = vec![];
                if self.peek().tok != Tok::RBrack {
                    loop {
                        items.push(self.parse_expr()?);
                        if self.peek().tok == Tok::Comma {
                            self.next();
                            if self.peek().tok == Tok::RBrack {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_tok(Tok::RBrack, "']' to close the list")?;
                Ok(Expr::List(items))
            }
            Tok::LBrace => {
                self.next();
                let mut entries = vec![];
                if self.peek().tok != Tok::RBrace {
                    loop {
                        let key = match &self.peek().tok {
                            Tok::Str(s) => s.clone(),
                            Tok::Ident(w) => w.clone(),
                            _ => return Err(self.err_here("expected a key (a word or string) in the map")),
                        };
                        self.next();
                        self.expect_tok(Tok::Colon, "':' between the key and value in a map")?;
                        let v = self.parse_expr()?;
                        entries.push((key, v));
                        if self.peek().tok == Tok::Comma {
                            self.next();
                            if self.peek().tok == Tok::RBrace {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_tok(Tok::RBrace, "'}' to close the map")?;
                Ok(Expr::Map(entries))
            }
            Tok::Ident(w) => match w.as_str() {
                "true" => {
                    self.next();
                    Ok(Expr::Bool(true))
                }
                "false" => {
                    self.next();
                    Ok(Expr::Bool(false))
                }
                "nothing" => {
                    self.next();
                    Ok(Expr::Nothing)
                }
                _ if RESERVED.contains(&w.as_str()) => Err(self.err_here(&format!(
                    "unexpected reserved word '{}' in an expression",
                    w
                ))),
                _ => {
                    self.next();
                    Ok(Expr::Var(w, t.line))
                }
            },
            Tok::Eof => Err(format!("line {}: reached end of input while parsing an expression", t.line)),
            _ => Err(format!("line {}: unexpected symbol in an expression", t.line)),
        }
    }
}

fn tok_sym(t: &Tok) -> &'static str {
    match t {
        Tok::LParen => "(",
        Tok::RParen => ")",
        Tok::LBrack => "[",
        Tok::RBrack => "]",
        Tok::LBrace => "{",
        Tok::RBrace => "}",
        Tok::Comma => ",",
        Tok::Colon => ":",
        Tok::Dot => ".",
        Tok::Plus => "+",
        Tok::Minus => "-",
        Tok::Star => "*",
        Tok::Slash => "/",
        Tok::Percent => "%",
        Tok::Lt => "<",
        Tok::Gt => ">",
        Tok::Le => "<=",
        Tok::Ge => ">=",
        Tok::EqEq => "==",
        Tok::Eq => "=",
        Tok::Neq => "!=",
        Tok::Eof => "end of input",
        Tok::Num(_) => "a number",
        Tok::Str(_) => "a string",
        Tok::Ident(_) => "a word",
    }
}
