// interp.rs — the LLML tree-walking interpreter
use std::collections::HashMap;

use crate::ast::{BinOp, Expr, Stmt, UnOp};
use crate::value::{display, equals, truthy, type_name, UserFn, Value};

pub struct RtError {
    pub msg: String,
    pub line: usize,
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Value),
    Stop,
}

pub struct Interp {
    /// scopes[0] is the global frame (builtins + modules + top-level variables).
    /// Function frames are pushed/popped; `scope_floor` hides outer frames from
    /// a running function so it can only see the globals and its own locals.
    scopes: Vec<HashMap<String, Value>>,
    scope_floor: usize,
    pub out: String,
    depth: usize,
    pub last_expr: Option<Value>,
}

const MAX_DEPTH: usize = 100;
const MAX_ITER: f64 = 10_000_000.0;

pub fn rt(msg: impl Into<String>, line: usize) -> RtError {
    RtError { msg: msg.into(), line }
}

impl Interp {
    pub fn new(globals: HashMap<String, Value>) -> Self {
        Interp { scopes: vec![globals], scope_floor: 0, out: String::new(), depth: 0, last_expr: None }
    }

    // ----- environment -----

    fn visible(&self) -> std::slice::Iter<'_, HashMap<String, Value>> {
        self.scopes[self.scope_floor.min(self.scopes.len())..].iter()
    }

    fn lookup(&self, name: &str) -> Option<&Value> {
        // local frames first (they shadow globals), then the global frame
        for scope in self.visible().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v);
            }
        }
        if self.scope_floor > 0 {
            if let Some(v) = self.scopes[0].get(name) {
                return Some(v);
            }
        }
        None
    }

    fn set_var(&mut self, name: &str, v: Value) {
        self.scopes.last_mut().unwrap().insert(name.to_string(), v);
    }

    fn suggest(&self, name: &str) -> String {
        for scope in self.visible().rev().chain(self.scopes[..1].iter()) {
            for k in scope.keys() {
                if k.eq_ignore_ascii_case(name) {
                    return format!(" Did you mean '{}'?", k);
                }
            }
        }
        String::new()
    }

    // ----- program execution -----

    pub fn run(&mut self, program: &[Stmt]) -> Result<(), RtError> {
        for stmt in program {
            match self.exec_stmt(stmt)? {
                Flow::Stop => break,
                _ => {}
            }
        }
        Ok(())
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Flow, RtError> {
        for s in stmts {
            let flow = self.exec_stmt(s)?;
            if !matches!(flow, Flow::Normal) {
                return Ok(flow);
            }
        }
        Ok(Flow::Normal)
    }

    fn assign_target(&mut self, target: &Expr, value: Value, line: usize) -> Result<(), RtError> {
        match target {
            Expr::Var(name, _) => {
                self.set_var(name, value);
                Ok(())
            }
            Expr::Index { obj, idx, line: l } => {
                let o = self.eval(obj)?;
                let i = self.eval(idx)?;
                match o {
                    Value::List(list) => {
                        let len = list.borrow().len();
                        let x = crate::value::as_num(&i).map_err(|e| rt(format!("{}{}", e, " — list indices must be numbers"), *l))?;
                        let pos = crate::value::as_index(x, len, "list index").map_err(|e| rt(e, *l))?;
                        list.borrow_mut()[pos] = value;
                        Ok(())
                    }
                    Value::Map(m) => {
                        let key = crate::value::as_str_v(&i).map_err(|_| {
                            rt("map keys must be strings — write map[\"key\"]", *l)
                        })?;
                        m.borrow_mut().set(key, value);
                        Ok(())
                    }
                    other => Err(rt(format!("cannot assign into an index of a {}", type_name(&other)), *l)),
                }
            }
            Expr::Field { obj, name, line: l } => {
                let o = self.eval(obj)?;
                match o {
                    Value::Map(m) => {
                        m.borrow_mut().set(name.clone(), value);
                        Ok(())
                    }
                    other => Err(rt(format!("cannot set a field on a {} — fields work on maps", type_name(&other)), *l)),
                }
            }
            _ => Err(rt("invalid assignment target", line)),
        }
    }

    fn exec_stmt(&mut self, s: &Stmt) -> Result<Flow, RtError> {
        match s {
            Stmt::Set { target, value, line } => {
                let v = self.eval(value)?;
                self.assign_target(target, v, *line)?;
                Ok(Flow::Normal)
            }
            Stmt::IncDec { target, amount, inc, line } => {
                let cur = self.eval(target)?;
                let cur = crate::value::as_num(&cur).map_err(|e| rt(format!("increase/decrease needs a number — {}", e), *line))?;
                let amt = self.eval(amount)?;
                let amt = crate::value::as_num(&amt).map_err(|e| rt(format!("increase/decrease needs a number — {}", e), *line))?;
                let v = if *inc { cur + amt } else { cur - amt };
                self.assign_target(target, Value::Num(v), *line)?;
                Ok(Flow::Normal)
            }
            Stmt::Say { exprs, newline, .. } => {
                let mut parts = vec![];
                for e in exprs {
                    parts.push(display(&self.eval(e)?));
                }
                self.out.push_str(&parts.join(" "));
                if *newline {
                    self.out.push('\n');
                }
                Ok(Flow::Normal)
            }
            Stmt::If { branches, else_body, .. } => {
                for (cond, body) in branches {
                    if truthy(&self.eval(cond)?) {
                        return self.exec_block(body);
                    }
                }
                if let Some(body) = else_body {
                    return self.exec_block(body);
                }
                Ok(Flow::Normal)
            }
            Stmt::RepeatRange { var, from, to, step, body, line } => {
                let from_v = crate::value::as_num(&self.eval(from)?).map_err(|e| rt(e, *line))?;
                let to_v = crate::value::as_num(&self.eval(to)?).map_err(|e| rt(e, *line))?;
                let step_v = match step {
                    Some(e) => {
                        let x = crate::value::as_num(&self.eval(e)?).map_err(|e| rt(e, *line))?;
                        if x == 0.0 {
                            return Err(rt("the step of a repeat loop cannot be 0", *line));
                        }
                        x
                    }
                    None => if from_v <= to_v { 1.0 } else { -1.0 },
                };
                let count = (((to_v - from_v) / step_v).abs() + 1.0).floor();
                if count > MAX_ITER {
                    return Err(rt(format!("the loop would run {} times — the limit is {} iterations", display_num(count), display_num(MAX_ITER)), *line));
                }
                let mut i = from_v;
                while (step_v > 0.0 && i <= to_v) || (step_v < 0.0 && i >= to_v) {
                    self.set_var(var, Value::Num(i));
                    match self.exec_block(body)? {
                        Flow::Normal => {}
                        Flow::Break => break,
                        Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Stop => return Ok(Flow::Stop),
                    }
                    i += step_v;
                }
                Ok(Flow::Normal)
            }
            Stmt::RepeatIn { var, iter, body, line } => {
                let it = self.eval(iter)?;
                let items: Vec<Value> = match &it {
                    Value::List(l) => l.borrow().clone(),
                    Value::Str(s) => s.chars().map(|c| Value::str(c.to_string())).collect(),
                    Value::Map(m) => m.borrow().keys().into_iter().map(Value::str).collect(),
                    Value::Tensor(t) => t.data.iter().map(|x| Value::Num(*x)).collect(),
                    Value::Num(_) => {
                        return Err(rt("cannot repeat over a number — use 'repeat with i from 1 to N'", *line));
                    }
                    other => {
                        return Err(rt(format!("cannot repeat over a {} — repeat works on lists, strings, maps and tensors", type_name(other)), *line));
                    }
                };
                for item in items {
                    self.set_var(var, item);
                    match self.exec_block(body)? {
                        Flow::Normal => {}
                        Flow::Break => break,
                        Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Stop => return Ok(Flow::Stop),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::RepeatTimes { count, body, line } => {
                let n = crate::value::as_num(&self.eval(count)?).map_err(|e| rt(e, *line))?;
                if n < 0.0 {
                    return Err(rt("repeat cannot run a negative number of times", *line));
                }
                if n > MAX_ITER {
                    return Err(rt(format!("repeat {} times exceeds the limit of {} iterations", display_num(n), display_num(MAX_ITER)), *line));
                }
                for _ in 0..n.floor() as usize {
                    match self.exec_block(body)? {
                        Flow::Normal => {}
                        Flow::Break => break,
                        Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Stop => return Ok(Flow::Stop),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::RepeatWhile { cond, body, line } => {
                let mut iterations = 0usize;
                loop {
                    if !truthy(&self.eval(cond)?) {
                        break;
                    }
                    iterations += 1;
                    if iterations as f64 > MAX_ITER {
                        return Err(rt(format!("the while loop ran more than {} iterations — stopping to avoid a hang", display_num(MAX_ITER)), *line));
                    }
                    match self.exec_block(body)? {
                        Flow::Normal => {}
                        Flow::Break => break,
                        Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Stop => return Ok(Flow::Stop),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Define { name, params, body, line } => {
                if self.scope_floor > 0 {
                    return Err(rt("define functions at the top level of the program (not inside other functions)", *line));
                }
                self.set_var(name, Value::Func(std::rc::Rc::new(UserFn { name: name.clone(), params: params.clone(), body: body.clone() })));
                Ok(Flow::Normal)
            }
            Stmt::Give { expr, line } => {
                if self.scope_floor == 0 {
                    return Err(rt("'give' can only be used inside a function", *line));
                }
                let v = match expr {
                    Some(e) => self.eval(e)?,
                    None => Value::Nothing,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Attempt { body, err_name, recover, line } => {
                match self.exec_block(body) {
                    Ok(flow) => Ok(flow),
                    Err(e) => {
                        self.set_var(err_name, Value::str(&e.msg));
                        self.exec_block(recover).map_err(|e2| rt(e2.msg, if e2.line == 0 { *line } else { e2.line }))
                    }
                }
            }
            Stmt::Raise { expr, line } => {
                let v = self.eval(expr)?;
                let msg = match &v {
                    Value::Str(s) => (**s).clone(),
                    other => display(other),
                };
                Err(rt(msg, *line))
            }
            Stmt::Use { modules, line } => {
                for m in modules {
                    match self.lookup(m) {
                        Some(Value::Module(_)) => {}
                        _ => {
                            return Err(rt(format!(
                                "unknown module '{}' — available modules: math, strings, random, json, tensor, tokens, model, data, time{}",
                                m,
                                self.suggest(m)
                            ), *line));
                        }
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Break(_) => Ok(Flow::Break),
            Stmt::Continue(_) => Ok(Flow::Continue),
            Stmt::Stop(_) => Ok(Flow::Stop),
            Stmt::ExprStmt { expr, .. } => {
                let v = self.eval(expr)?;
                self.last_expr = Some(v);
                Ok(Flow::Normal)
            }
        }
    }

    // ----- expression evaluation -----

    fn eval_args(&mut self, args: &[Expr]) -> Result<Vec<Value>, RtError> {
        let mut out = vec![];
        for a in args {
            out.push(self.eval(a)?);
        }
        Ok(out)
    }

    fn call_user(&mut self, u: &std::rc::Rc<UserFn>, args: Vec<Value>, line: usize) -> Result<Value, RtError> {
        if self.depth >= MAX_DEPTH {
            return Err(rt(format!(
                "function '{}' went deeper than the recursion limit of {} — is the base case missing?",
                u.name, MAX_DEPTH
            ), line));
        }
        if args.len() != u.params.len() {
            return Err(rt(format!(
                "function '{}' expects {} argument(s) ({}), got {}",
                u.name,
                u.params.len(),
                u.params.join(", "),
                args.len()
            ), line));
        }
        let saved_floor = self.scope_floor;
        self.scope_floor = self.scopes.len();
        let mut frame = HashMap::new();
        for (p, v) in u.params.iter().zip(args.into_iter()) {
            frame.insert(p.clone(), v);
        }
        self.scopes.push(frame);
        self.depth += 1;
        let result = self.exec_block(&u.body);
        self.depth -= 1;
        self.scopes.pop();
        self.scope_floor = saved_floor;
        match result {
            Ok(Flow::Return(v)) => Ok(v),
            Ok(_) => Ok(Value::Nothing),
            Err(e) => Err(e),
        }
    }

    fn do_ask(&mut self, args: &[Value], line: usize) -> Result<Value, RtError> {
        let prompt = args.iter().map(display).collect::<Vec<_>>().join(" ");
        self.out.push_str(&prompt);
        {
            use std::io::Write;
            print!("{}", self.out);
            self.out.clear();
            std::io::stdout().flush().map_err(|e| rt(format!("could not write output: {}", e), line))?;
        }
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|e| rt(format!("could not read input: {}", e), line))?;
        Ok(Value::str(input.trim_end_matches(['\n', '\r'])))
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, RtError> {
        match e {
            Expr::Num(x) => Ok(Value::Num(*x)),
            Expr::Str(s) => Ok(Value::str(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Nothing => Ok(Value::Nothing),
            Expr::List(items) => {
                let mut out = vec![];
                for item in items {
                    out.push(self.eval(item)?);
                }
                Ok(Value::list(out))
            }
            Expr::Map(entries) => {
                let mut m = crate::value::OrderedMap::new();
                for (k, v) in entries {
                    let val = self.eval(v)?;
                    m.set(k.clone(), val);
                }
                Ok(Value::map(m))
            }
            Expr::Var(name, line) => match self.lookup(name) {
                Some(v) => Ok(v.clone()),
                None => Err(rt(format!("unknown variable '{}'{}", name, self.suggest(name)), *line)),
            },
            Expr::Call { callee, args, line } => {
                // builtins callable without a registry entry
                if let Expr::Var(name, _) = &**callee {
                    if name == "say" {
                        let vals = self.eval_args(args)?;
                        self.out.push_str(&vals.iter().map(display).collect::<Vec<_>>().join(" "));
                        self.out.push('\n');
                        return Ok(Value::Nothing);
                    }
                    if name == "write" {
                        let vals = self.eval_args(args)?;
                        self.out.push_str(&vals.iter().map(display).collect::<Vec<_>>().join(" "));
                        return Ok(Value::Nothing);
                    }
                    if name == "ask" {
                        let vals = self.eval_args(args)?;
                        return self.do_ask(&vals, *line);
                    }
                }
                let f = self.eval(callee)?;
                let vals = self.eval_args(args)?;
                match f {
                    Value::Func(u) => self.call_user(&u, vals, *line),
                    Value::Native(nf, _name) => (nf)(&vals).map_err(|msg| rt(msg, *line)),
                    Value::Module(m) => Err(rt(format!(
                        "'{}' is a module — call one of its functions like {}.fn(...); see docs/STDLIB.md",
                        m.name, m.name
                    ), *line)),
                    other => Err(rt(format!("a {} is not callable — only functions can be called with (...)", type_name(&other)), *line)),
                }
            }
            Expr::Index { obj, idx, line } => {
                let o = self.eval(obj)?;
                let i = self.eval(idx)?;
                match o {
                    Value::List(l) => {
                        let len = l.borrow().len();
                        let x = crate::value::as_num(&i).map_err(|e| rt(format!("{} — list indices must be numbers", e), *line))?;
                        let pos = crate::value::as_index(x, len, "list index").map_err(|e| rt(e, *line))?;
                        Ok(l.borrow()[pos].clone())
                    }
                    Value::Str(s) => {
                        let chars: Vec<char> = s.chars().collect();
                        let x = crate::value::as_num(&i).map_err(|e| rt(format!("{} — string indices must be numbers", e), *line))?;
                        let pos = crate::value::as_index(x, chars.len(), "string index").map_err(|e| rt(e, *line))?;
                        Ok(Value::str(chars[pos].to_string()))
                    }
                    Value::Map(m) => {
                        let key = match &i {
                            Value::Str(k) => (**k).clone(),
                            other => {
                                return Err(rt(format!("map keys must be strings — got a {}", type_name(other)), *line));
                            }
                        };
                        match m.borrow().get(&key) {
                            Some(v) => Ok(v.clone()),
                            None => Err(rt(format!("the map has no key '{}'", key), *line)),
                        }
                    }
                    Value::Tensor(t) => {
                        if t.shape.len() != 1 {
                            return Err(rt(format!("only 1-D tensors can be indexed with [i] (this one has shape [{}]) — use tensor.row(), tensor.tolist() or tensor.describe()", t.shape_str()), *line));
                        }
                        let x = crate::value::as_num(&i).map_err(|e| rt(format!("{} — tensor indices must be numbers", e), *line))?;
                        let pos = crate::value::as_index(x, t.data.len(), "tensor index").map_err(|e| rt(e, *line))?;
                        Ok(Value::Num(t.data[pos]))
                    }
                    other => Err(rt(format!("cannot index into a {}", type_name(&other)), *line)),
                }
            }
            Expr::Field { obj, name, line } => {
                let o = self.eval(obj)?;
                match o {
                    Value::Map(m) => match m.borrow().get(name) {
                        Some(v) => Ok(v.clone()),
                        None => Err(rt(format!("the map has no key '{}'", name), *line)),
                    },
                    Value::Module(m) => match m.fns.get(name) {
                        Some(f) => Ok(Value::Native(f.clone(), std::rc::Rc::new(format!("{}.{}", m.name, name)))),
                        None => match m.consts.get(name) {
                            Some(c) => Ok(c.clone()),
                            None => Err(rt(format!("module '{}' has no function '{}' — see docs/STDLIB.md", m.name, name), *line)),
                        },
                    },
                    Value::Tensor(_) => Err(rt("tensors have no fields — use tensor.shape(t), tensor.describe(t) etc.", *line)),
                    Value::Model(_) => Err(rt("models have no fields — use model.info(m) and the other model functions", *line)),
                    other => Err(rt(format!("a {} has no fields — dot access works on maps and modules", type_name(&other)), *line)),
                }
            }
            Expr::Unary { op, expr, line } => {
                let v = self.eval(expr)?;
                match op {
                    UnOp::Neg => {
                        let x = crate::value::as_num(&v).map_err(|e| rt(format!("cannot negate — {}", e), *line))?;
                        Ok(Value::Num(-x))
                    }
                    UnOp::Not => Ok(Value::Bool(!truthy(&v))),
                }
            }
            Expr::Binary { op, left, right, line } => {
                // short-circuit logic first
                if *op == BinOp::Or {
                    let l = self.eval(left)?;
                    if truthy(&l) {
                        return Ok(Value::Bool(true));
                    }
                    let r = self.eval(right)?;
                    return Ok(Value::Bool(truthy(&r)));
                }
                if *op == BinOp::And {
                    let l = self.eval(left)?;
                    if !truthy(&l) {
                        return Ok(Value::Bool(false));
                    }
                    let r = self.eval(right)?;
                    return Ok(Value::Bool(truthy(&r)));
                }
                let l = self.eval(left)?;
                let r = self.eval(right)?;
                self.apply_binop(*op, l, r, *line)
            }
            Expr::TypeIs { expr, ty, line } => {
                let v = self.eval(expr)?;
                let is = match ty.as_str() {
                    "number" => matches!(v, Value::Num(_)),
                    "string" => matches!(v, Value::Str(_)),
                    "boolean" => matches!(v, Value::Bool(_)),
                    "nothing" => matches!(v, Value::Nothing),
                    "list" => matches!(v, Value::List(_)),
                    "map" => matches!(v, Value::Map(_)),
                    "function" => matches!(v, Value::Func(_) | Value::Native(..)),
                    "module" => matches!(v, Value::Module(_)),
                    "tensor" => matches!(v, Value::Tensor(_)),
                    "model" => matches!(v, Value::Model(_)),
                    _ => return Err(rt(format!("unknown type '{}'", ty), *line)),
                };
                Ok(Value::Bool(is))
            }
        }
    }

    fn apply_binop(&mut self, op: BinOp, l: Value, r: Value, line: usize) -> Result<Value, RtError> {
        match op {
            BinOp::Add => match (&l, &r) {
                (Value::Num(x), Value::Num(y)) => Ok(Value::Num(x + y)),
                (Value::Str(s), other) => Ok(Value::str(format!("{}{}", s, display(other)))),
                (other, Value::Str(s)) => Ok(Value::str(format!("{}{}", display(other), s))),
                (Value::List(a), Value::List(b)) => {
                    let mut items = a.borrow().clone();
                    items.extend(b.borrow().iter().cloned());
                    Ok(Value::list(items))
                }
                _ => Err(rt(format!("cannot add a {} and a {} — convert with str() or add matching types", type_name(&l), type_name(&r)), line)),
            },
            BinOp::Sub => match (&l, &r) {
                (Value::Num(x), Value::Num(y)) => Ok(Value::Num(x - y)),
                _ => Err(rt(format!("cannot subtract a {} from a {} — subtraction works on numbers", type_name(&r), type_name(&l)), line)),
            },
            BinOp::Mul => match (&l, &r) {
                (Value::Num(x), Value::Num(y)) => Ok(Value::Num(x * y)),
                (Value::Str(s), Value::Num(n)) | (Value::Num(n), Value::Str(s)) => repeat_str(s, *n, line).map(Value::str),
                (Value::List(items), Value::Num(n)) | (Value::Num(n), Value::List(items)) => {
                    let n_f = *n;
                    if n_f.fract() != 0.0 || n_f < 0.0 {
                        return Err(rt(format!("cannot repeat a list {} times — the count must be a whole number >= 0", display_num(n_f)), line));
                    }
                    if (items.borrow().len() as f64) * n_f > 10_000_000.0 {
                        return Err(rt("the repeated list would be too large", line));
                    }
                    let mut out = vec![];
                    for _ in 0..n_f as usize {
                        out.extend(items.borrow().iter().cloned());
                    }
                    Ok(Value::list(out))
                }
                _ => Err(rt(format!("cannot multiply a {} and a {} — multiplication works on numbers", type_name(&l), type_name(&r)), line)),
            },
            BinOp::Div => match (&l, &r) {
                (Value::Num(x), Value::Num(y)) => {
                    if *y == 0.0 {
                        return Err(rt("division by zero", line));
                    }
                    Ok(Value::Num(x / y))
                }
                _ => Err(rt(format!("cannot divide a {} by a {} — division works on numbers", type_name(&l), type_name(&r)), line)),
            },
            BinOp::Mod => match (&l, &r) {
                (Value::Num(x), Value::Num(y)) => {
                    if *y == 0.0 {
                        return Err(rt("modulo by zero", line));
                    }
                    let mut m = x % y;
                    if m != 0.0 && (m < 0.0) != (*y < 0.0) {
                        m += y;
                    }
                    Ok(Value::Num(m))
                }
                _ => Err(rt(format!("cannot take {} modulo {} — modulo works on numbers", display(&l), display(&r)), line)),
            },
            BinOp::Eq => Ok(Value::Bool(equals(&l, &r))),
            BinOp::Neq => Ok(Value::Bool(!equals(&l, &r))),
            BinOp::Lt => Ok(Value::Bool(crate::value::compare("<", &l, &r).map_err(|e| rt(e, line))?)),
            BinOp::Gt => Ok(Value::Bool(crate::value::compare(">", &l, &r).map_err(|e| rt(e, line))?)),
            BinOp::Le => Ok(Value::Bool(crate::value::compare("<=", &l, &r).map_err(|e| rt(e, line))?)),
            BinOp::Ge => Ok(Value::Bool(crate::value::compare(">=", &l, &r).map_err(|e| rt(e, line))?)),
            BinOp::In => match (&l, &r) {
                (Value::Str(needle), Value::Str(hay)) => Ok(Value::Bool(hay.contains(&**needle))),
                (item, Value::List(l)) => {
                    let found = l.borrow().iter().any(|v| equals(v, item));
                    Ok(Value::Bool(found))
                }
                (Value::Str(k), Value::Map(m)) => Ok(Value::Bool(m.borrow().get(k).is_some())),
                _ => Err(rt(format!(
                    "'in' works with a string in a string, an item in a list, or a key in a map — got {} in {}",
                    type_name(&l),
                    type_name(&r)
                ), line)),
            },
            BinOp::And | BinOp::Or => unreachable!("handled above"),
        }
    }
}

fn repeat_str(s: &str, n: f64, line: usize) -> Result<String, RtError> {
    if n.fract() != 0.0 || n < 0.0 {
        return Err(rt(format!("cannot repeat a string {} times — the count must be a whole number >= 0", display_num(n)), line));
    }
    if (s.chars().count() as f64) * n > 10_000_000.0 {
        return Err(rt("the repeated string would be too large", line));
    }
    Ok(s.repeat(n as usize))
}

fn display_num(x: f64) -> String {
    crate::value::num_display(x)
}
