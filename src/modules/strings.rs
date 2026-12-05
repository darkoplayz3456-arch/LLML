// modules/strings.rs — text processing functions
use crate::modules::{arg_num, arg_str, arity};
use crate::value::Value;
use crate::value::num_display;

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("upper", Rc_fn(|a| {
            arity(a, 1, "strings.upper")?;
            Ok(Value::str(arg_str(a, 0, "strings.upper")?.to_uppercase()))
        })),
        ("lower", Rc_fn(|a| {
            arity(a, 1, "strings.lower")?;
            Ok(Value::str(arg_str(a, 0, "strings.lower")?.to_lowercase()))
        })),
        ("trim", Rc_fn(|a| {
            arity(a, 1, "strings.trim")?;
            Ok(Value::str(arg_str(a, 0, "strings.trim")?.trim().to_string()))
        })),
        ("length", Rc_fn(|a| {
            arity(a, 1, "strings.length")?;
            Ok(Value::Num(arg_str(a, 0, "strings.length")?.chars().count() as f64))
        })),
        ("split", Rc_fn(|a| {
            arity(a, 2, "strings.split")?;
            let s = arg_str(a, 0, "strings.split")?;
            let sep = arg_str(a, 1, "strings.split")?;
            if sep.is_empty() {
                return Err("strings.split(): separator cannot be empty — split on '' gives characters, use strings.characters()".into());
            }
            Ok(Value::list(s.split(&sep).map(Value::str).collect()))
        })),
        ("join", Rc_fn(|a| {
            arity(a, 2, "strings.join")?;
            let l = crate::value::as_list_v(&a[0]).map_err(|e| format!("strings.join(): {}", e))?;
            let sep = arg_str(a, 1, "strings.join")?;
            let l = l.borrow();
            let parts: Vec<String> = l.iter().map(crate::value::display).collect();
            Ok(Value::str(parts.join(&sep)))
        })),
        ("contains", Rc_fn(|a| {
            arity(a, 2, "strings.contains")?;
            Ok(Value::Bool(arg_str(a, 0, "strings.contains")?.contains(&arg_str(a, 1, "strings.contains")?)))
        })),
        ("starts_with", Rc_fn(|a| {
            arity(a, 2, "strings.starts_with")?;
            Ok(Value::Bool(arg_str(a, 0, "strings.starts_with")?.starts_with(&arg_str(a, 1, "strings.starts_with")?)))
        })),
        ("ends_with", Rc_fn(|a| {
            arity(a, 2, "strings.ends_with")?;
            Ok(Value::Bool(arg_str(a, 0, "strings.ends_with")?.ends_with(&arg_str(a, 1, "strings.ends_with")?)))
        })),
        ("replace", Rc_fn(|a| {
            arity(a, 3, "strings.replace")?;
            let s = arg_str(a, 0, "strings.replace")?;
            let from = arg_str(a, 1, "strings.replace")?;
            let to = arg_str(a, 2, "strings.replace")?;
            if from.is_empty() {
                return Err("strings.replace(): search cannot be empty".into());
            }
            Ok(Value::str(s.replace(&from, &to)))
        })),
        ("words", Rc_fn(|a| {
            arity(a, 1, "strings.words")?;
            let s = arg_str(a, 0, "strings.words")?;
            Ok(Value::list(crate::modules::tokens::tokenize_words(&s, false).into_iter().map(Value::str).collect()))
        })),
        ("characters", Rc_fn(|a| {
            arity(a, 1, "strings.characters")?;
            Ok(Value::list(arg_str(a, 0, "strings.characters")?.chars().map(Value::str).collect()))
        })),
        ("title_case", Rc_fn(|a| {
            arity(a, 1, "strings.title_case")?;
            let s = arg_str(a, 0, "strings.title_case")?;
            let out: String = crate::modules::tokens::tokenize_words(&s, false)
                .join(" ")
                .split(' ')
                .map(|w| {
                    let mut c = w.chars();
                    match c.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            Ok(Value::str(out))
        })),
        ("pad_left", Rc_fn(|a| {
            pad(a, true)
        })),
        ("pad_right", Rc_fn(|a| {
            pad(a, false)
        })),
        ("repeat", Rc_fn(|a| {
            arity(a, 2, "strings.repeat")?;
            let s = arg_str(a, 0, "strings.repeat")?;
            let n = arg_num(a, 1, "strings.repeat")?;
            if n.fract() != 0.0 || n < 0.0 {
                return Err(format!("strings.repeat(): the count must be a whole number >= 0, got {}", num_display(n)));
            }
            if n as usize > 1_000_000 {
                return Err("strings.repeat(): count cannot exceed 1,000,000".into());
            }
            Ok(Value::str(s.repeat(n as usize)))
        })),
        ("format", Rc_fn(|a| {
            if a.is_empty() {
                return Err("strings.format(): expects a template plus arguments".into());
            }
            let template = crate::value::as_str_v(&a[0]).map_err(|e| format!("strings.format(): {}", e))?;
            let mut out = String::new();
            let mut arg_i = 1;
            let mut chars = template.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '{' && chars.peek() == Some(&'}') {
                    chars.next();
                    if arg_i >= a.len() {
                        return Err("strings.format(): not enough arguments for the {} placeholders".into());
                    }
                    out.push_str(&crate::value::display(&a[arg_i]));
                    arg_i += 1;
                } else {
                    out.push(c);
                }
            }
            Ok(Value::str(out))
        })),
        ("slice", Rc_fn(|a| {
            if a.len() < 2 || a.len() > 3 {
                return Err("strings.slice() expects 2 or 3 arguments — strings.slice(text, start, end?)".into());
            }
            let s = arg_str(a, 0, "strings.slice")?;
            let chars: Vec<char> = s.chars().collect();
            let start = crate::value::as_num(&a[1]).map_err(|e| format!("strings.slice(): {}", e))?;
            let end = if a.len() == 3 {
                Some(crate::value::as_num(&a[2]).map_err(|e| format!("strings.slice(): {}", e))?)
            } else {
                None
            };
            let (s2, e2) = crate::value::norm_range(start, end, chars.len(), "strings.slice()").map_err(|e| format!("{}", e))?;
            Ok(Value::str(chars[s2..e2].iter().collect::<String>()))
        })),
        ("find", Rc_fn(|a| {
            arity(a, 2, "strings.find")?;
            let h = arg_str(a, 0, "strings.find")?;
            let n = arg_str(a, 1, "strings.find")?;
            let idx = h.find(&n).map(|b| h[..b].chars().count());
            Ok(Value::Num(idx.map(|i| i as f64).unwrap_or(-1.0)))
        })),
        ("char_at", Rc_fn(|a| {
            arity(a, 2, "strings.char_at")?;
            let s = arg_str(a, 0, "strings.char_at")?;
            let i = arg_num(a, 1, "strings.char_at")?;
            let chars: Vec<char> = s.chars().collect();
            let idx = crate::value::as_index(i, chars.len(), "strings.char_at index").map_err(|e| format!("strings.char_at(): {}", e))?;
            Ok(Value::str(chars[idx].to_string()))
        })),
        ("code_at", Rc_fn(|a| {
            arity(a, 2, "strings.code_at")?;
            let s = arg_str(a, 0, "strings.code_at")?;
            let i = arg_num(a, 1, "strings.code_at")?;
            let chars: Vec<char> = s.chars().collect();
            let idx = crate::value::as_index(i, chars.len(), "strings.code_at index").map_err(|e| format!("strings.code_at(): {}", e))?;
            Ok(Value::Num(chars[idx] as u32 as f64))
        })),
        ("from_code", Rc_fn(|a| {
            arity(a, 1, "strings.from_code")?;
            let n = arg_num(a, 0, "strings.from_code")?;
            if n.fract() != 0.0 || n < 0.0 || n > 1_114_111.0 {
                return Err(format!("strings.from_code(): {} is not a valid character code", num_display(n)));
            }
            let ch = char::from_u32(n as u32).ok_or_else(|| "strings.from_code(): invalid character code".to_string())?;
            Ok(Value::str(ch.to_string()))
        })),
    ];
    ("strings".to_string(), crate::modules::module_def("strings", f))
}

#[allow(non_snake_case)]
fn Rc_fn(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> crate::value::NativeFn {
    std::rc::Rc::new(f)
}

fn pad(a: &[Value], left: bool) -> Result<Value, String> {
    if a.len() < 2 || a.len() > 3 {
        return Err("strings.pad_left()/pad_right() expect 2 or 3 arguments — (text, width, pad_char?)".into());
    }
    let s = arg_str(a, 0, "strings.pad")?;
    let width = arg_num(a, 1, "strings.pad")?;
    let pad_char = if a.len() == 3 {
        let p = arg_str(a, 2, "strings.pad")?;
        p.chars().next().unwrap_or(' ')
    } else {
        ' '
    };
    let width = width.floor().max(0.0) as usize;
    let cur = s.chars().count();
    if cur >= width {
        return Ok(Value::str(s));
    }
    let pad_str: String = std::iter::repeat(pad_char).take(width - cur).collect();
    Ok(Value::str(if left { pad_str + &s } else { s + &pad_str }))
}
