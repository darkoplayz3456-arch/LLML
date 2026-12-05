// lexer.rs — tokenizer for LLML source code
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    LParen, RParen, LBrack, RBrack, LBrace, RBrace,
    Comma, Colon, Dot, Plus, Minus, Star, Slash, Percent,
    Lt, Gt, Le, Ge, EqEq, Eq, Neq,
    Eof,
}

#[derive(Debug, Clone)]
pub struct T {
    pub tok: Tok,
    pub line: usize,
}

pub struct LexError {
    pub msg: String,
    pub line: usize,
}

pub fn lex(src: &str) -> Result<Vec<T>, LexError> {
    let c: Vec<char> = src.chars().collect();
    let n = c.len();
    let mut toks: Vec<T> = vec![];
    let mut i = 0usize;
    let mut line = 1usize;

    while i < n {
        let ch = c[i];
        match ch {
            ' ' | '\t' | '\r' => { i += 1; }
            '\n' => { line += 1; i += 1; }
            '#' => { while i < n && c[i] != '\n' { i += 1; } }
            '/' if i + 1 < n && c[i + 1] == '/' => { while i < n && c[i] != '\n' { i += 1; } }
            '"' | '\'' => {
                let quote = ch;
                let start_line = line;
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < n {
                    let ch2 = c[i];
                    if ch2 == quote { closed = true; i += 1; break; }
                    if ch2 == '\\' {
                        i += 1;
                        if i >= n { break; }
                        match c[i] {
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            'r' => s.push('\r'),
                            '"' => s.push('"'),
                            '\'' => s.push('\''),
                            other => { s.push('\\'); s.push(other); }
                        }
                        i += 1;
                    } else {
                        if ch2 == '\n' { line += 1; }
                        s.push(ch2);
                        i += 1;
                    }
                }
                if !closed {
                    return Err(LexError { msg: "unterminated string — missing closing quote".into(), line: start_line });
                }
                toks.push(T { tok: Tok::Str(s), line: start_line });
            }
            '0'..='9' => {
                let start = i;
                let start_line = line;
                while i < n && c[i].is_ascii_digit() { i += 1; }
                if i + 1 < n && c[i] == '.' && c[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < n && c[i].is_ascii_digit() { i += 1; }
                }
                let text: String = c[start..i].iter().collect();
                let x: f64 = text.parse().map_err(|_| LexError { msg: format!("bad number '{}'", text), line: start_line })?;
                toks.push(T { tok: Tok::Num(x), line: start_line });
            }
            _ if ch.is_alphabetic() || ch == '_' => {
                let start = i;
                let start_line = line;
                while i < n && (c[i].is_alphanumeric() || c[i] == '_') { i += 1; }
                let word: String = c[start..i].iter().collect();
                if word == "note" { while i < n && c[i] != '\n' { i += 1; } continue; }
                toks.push(T { tok: Tok::Ident(word), line: start_line });
            }
            '(' => { toks.push(T { tok: Tok::LParen, line }); i += 1; }
            ')' => { toks.push(T { tok: Tok::RParen, line }); i += 1; }
            '[' => { toks.push(T { tok: Tok::LBrack, line }); i += 1; }
            ']' => { toks.push(T { tok: Tok::RBrack, line }); i += 1; }
            '{' => { toks.push(T { tok: Tok::LBrace, line }); i += 1; }
            '}' => { toks.push(T { tok: Tok::RBrace, line }); i += 1; }
            ',' => { toks.push(T { tok: Tok::Comma, line }); i += 1; }
            ':' => { toks.push(T { tok: Tok::Colon, line }); i += 1; }
            '.' => { toks.push(T { tok: Tok::Dot, line }); i += 1; }
            '+' => { toks.push(T { tok: Tok::Plus, line }); i += 1; }
            '-' => { toks.push(T { tok: Tok::Minus, line }); i += 1; }
            '*' => { toks.push(T { tok: Tok::Star, line }); i += 1; }
            '%' => { toks.push(T { tok: Tok::Percent, line }); i += 1; }
            '/' => { toks.push(T { tok: Tok::Slash, line }); i += 1; }
            '<' => {
                if i + 1 < n && c[i + 1] == '=' { toks.push(T { tok: Tok::Le, line }); i += 2; }
                else { toks.push(T { tok: Tok::Lt, line }); i += 1; }
            }
            '>' => {
                if i + 1 < n && c[i + 1] == '=' { toks.push(T { tok: Tok::Ge, line }); i += 2; }
                else { toks.push(T { tok: Tok::Gt, line }); i += 1; }
            }
            '=' => {
                if i + 1 < n && c[i + 1] == '=' { toks.push(T { tok: Tok::EqEq, line }); i += 2; }
                else { toks.push(T { tok: Tok::Eq, line }); i += 1; }
            }
            '!' => {
                if i + 1 < n && c[i + 1] == '=' { toks.push(T { tok: Tok::Neq, line }); i += 2; }
                else {
                    return Err(LexError { msg: "unexpected '!' — for inequality write 'is not' or '!='".into(), line });
                }
            }
            other => {
                return Err(LexError { msg: format!("unexpected character '{}'", other), line });
            }
        }
    }
    toks.push(T { tok: Tok::Eof, line });
    Ok(toks)
}
