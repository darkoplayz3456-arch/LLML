// json.rs — JSON parser & serializer (zero dependencies)
use crate::value::{num_display, type_name, OrderedMap, Value};

pub fn parse_json(s: &str) -> Result<Value, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut p = Jp { c: chars, i: 0 };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i < p.c.len() {
        return Err(format!("invalid JSON: unexpected content after the value at position {}", p.i));
    }
    Ok(v)
}

struct Jp {
    c: Vec<char>,
    i: usize,
}

impl Jp {
    fn ws(&mut self) {
        while self.i < self.c.len() && matches!(self.c[self.i], ' ' | '\t' | '\n' | '\r') {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > 64 {
            return Err("invalid JSON: nesting too deep".into());
        }
        match self.peek() {
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('"') => Ok(Value::str(self.string()?)),
            Some('t') => self.lit("true", Value::Bool(true)),
            Some('f') => self.lit("false", Value::Bool(false)),
            Some('n') => self.lit("null", Value::Nothing),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(),
            Some(c) => Err(format!("invalid JSON: unexpected '{}' at position {}", c, self.i)),
            None => Err("invalid JSON: unexpected end of input".into()),
        }
    }

    fn lit(&mut self, word: &str, v: Value) -> Result<Value, String> {
        for exp in word.chars() {
            match self.peek() {
                Some(c) if c == exp => self.i += 1,
                _ => return Err(format!("invalid JSON: bad literal at position {}", self.i)),
            }
        }
        Ok(v)
    }

    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        if self.peek() == Some('-') {
            self.i += 1;
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-')
        {
            self.i += 1;
        }
        let t: String = self.c[start..self.i].iter().collect();
        t.parse::<f64>()
            .map(Value::Num)
            .map_err(|_| format!("invalid JSON: bad number '{}' at position {}", t, start))
    }

    fn string(&mut self) -> Result<String, String> {
        self.i += 1; // opening quote
        let mut s = String::new();
        while let Some(c) = self.peek() {
            self.i += 1;
            match c {
                '"' => return Ok(s),
                '\\' => match self.peek() {
                    Some('n') => { s.push('\n'); self.i += 1; }
                    Some('t') => { s.push('\t'); self.i += 1; }
                    Some('r') => { s.push('\r'); self.i += 1; }
                    Some('b') => { s.push('\u{8}'); self.i += 1; }
                    Some('f') => { s.push('\u{c}'); self.i += 1; }
                    Some('"') => { s.push('"'); self.i += 1; }
                    Some('\\') => { s.push('\\'); self.i += 1; }
                    Some('/') => { s.push('/'); self.i += 1; }
                    Some('u') => {
                        self.i += 1;
                        let hex: String = self.c.get(self.i..self.i + 4).unwrap_or(&[]).iter().collect();
                        if hex.len() != 4 {
                            return Err("invalid JSON: bad \\u escape".into());
                        }
                        self.i += 4;
                        let n = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "invalid JSON: bad \\u escape".to_string())?;
                        if (0xD800..=0xDBFF).contains(&n) {
                            // high surrogate — try to pair with a low surrogate
                            if self.c.get(self.i) == Some(&'\\') && self.c.get(self.i + 1) == Some(&'u') {
                                let hex2: String = self.c.get(self.i + 2..self.i + 6).unwrap_or(&[]).iter().collect();
                                if hex2.len() == 4 {
                                    if let Ok(n2) = u32::from_str_radix(&hex2, 16) {
                                        if (0xDC00..=0xDFFF).contains(&n2) {
                                            self.i += 6;
                                            let cp = 0x10000 + ((n - 0xD800) << 10) + (n2 - 0xDC00);
                                            if let Some(ch) = char::from_u32(cp) {
                                                s.push(ch);
                                                continue;
                                            }
                                        }
                                    }
                                }
                            }
                            s.push('\u{FFFD}');
                        } else {
                            s.push(char::from_u32(n).unwrap_or('\u{FFFD}'));
                        }
                    }
                    _ => return Err(format!("invalid JSON: bad escape at position {}", self.i)),
                },
                c => s.push(c),
            }
        }
        Err("invalid JSON: unterminated string".into())
    }

    fn array(&mut self, depth: usize) -> Result<Value, String> {
        self.i += 1;
        let mut items = vec![];
        self.ws();
        if self.peek() == Some(']') {
            self.i += 1;
            return Ok(Value::list(items));
        }
        loop {
            self.ws();
            items.push(self.value(depth + 1)?);
            self.ws();
            match self.peek() {
                Some(',') => { self.i += 1; }
                Some(']') => { self.i += 1; break; }
                _ => return Err(format!("invalid JSON: expected ',' or ']' at position {}", self.i)),
            }
        }
        Ok(Value::list(items))
    }

    fn object(&mut self, depth: usize) -> Result<Value, String> {
        self.i += 1;
        let mut m = OrderedMap::new();
        self.ws();
        if self.peek() == Some('}') {
            self.i += 1;
            return Ok(Value::map(m));
        }
        loop {
            self.ws();
            if self.peek() != Some('"') {
                return Err(format!("invalid JSON: expected a string key at position {}", self.i));
            }
            let k = self.string()?;
            self.ws();
            if self.peek() != Some(':') {
                return Err(format!("invalid JSON: expected ':' at position {}", self.i));
            }
            self.i += 1;
            self.ws();
            let v = self.value(depth + 1)?;
            m.set(k, v);
            self.ws();
            match self.peek() {
                Some(',') => { self.i += 1; }
                Some('}') => { self.i += 1; break; }
                _ => return Err(format!("invalid JSON: expected ',' or '}}' at position {}", self.i)),
            }
        }
        Ok(Value::map(m))
    }
}

pub fn stringify(v: &Value, pretty: bool) -> Result<String, String> {
    let mut s = String::new();
    write_val(&mut s, v, pretty, 0)?;
    Ok(s)
}

fn write_val(s: &mut String, v: &Value, pretty: bool, ind: usize) -> Result<(), String> {
    match v {
        Value::Num(x) => {
            if x.is_finite() {
                s.push_str(&num_display(*x));
            } else {
                s.push_str("null");
            }
        }
        Value::Str(t) => {
            s.push('"');
            escape(s, t);
            s.push('"');
        }
        Value::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
        Value::Nothing => s.push_str("null"),
        Value::Tensor(t) => {
            let nested = t.to_value();
            write_val(s, &nested, pretty, ind)?;
        }
        Value::List(l) => {
            let l = l.borrow();
            if l.is_empty() {
                s.push_str("[]");
                return Ok(());
            }
            s.push('[');
            for (i, item) in l.iter().enumerate() {
                if i > 0 {
                    if pretty {
                        s.push(',');
                    } else {
                        s.push_str(", ");
                    }
                }
                if pretty {
                    s.push('\n');
                    s.push_str(&"  ".repeat(ind + 1));
                }
                write_val(s, item, pretty, ind + 1)?;
            }
            if pretty {
                s.push('\n');
                s.push_str(&"  ".repeat(ind));
            }
            s.push(']');
        }
        Value::Map(m) => {
            let m = m.borrow();
            if m.entries.is_empty() {
                s.push_str("{}");
                return Ok(());
            }
            s.push('{');
            for (i, (k, val)) in m.entries.iter().enumerate() {
                if i > 0 {
                    if pretty {
                        s.push(',');
                    } else {
                        s.push_str(", ");
                    }
                }
                if pretty {
                    s.push('\n');
                    s.push_str(&"  ".repeat(ind + 1));
                }
                s.push('"');
                escape(s, k);
                s.push_str("\": ");
                write_val(s, val, pretty, ind + 1)?;
            }
            if pretty {
                s.push('\n');
                s.push_str(&"  ".repeat(ind));
            }
            s.push('}');
        }
        other => {
            return Err(format!("cannot serialize a {} to JSON", type_name(other)));
        }
    }
    Ok(())
}

fn escape(s: &mut String, t: &str) {
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\t' => s.push_str("\\t"),
            '\r' => s.push_str("\\r"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
}
