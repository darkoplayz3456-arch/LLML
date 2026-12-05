// modules/tokens.rs — tokenization: words, characters, vocabularies, encode/decode
use crate::modules::{arg_map, arg_num, arg_str, arity};
use crate::value::{num_display, Value};

/// Split text into word tokens: runs of letters/digits (+_ ' -) and single punctuation chars.
pub fn tokenize_words(s: &str, lower: bool) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() || c == '_' || c == '\'' || c == '-' {
            if lower {
                for lc in c.to_lowercase() {
                    cur.push(lc);
                }
            } else {
                cur.push(c);
            }
        } else {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            if !c.is_whitespace() {
                out.push(c.to_string());
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn vocab_id(vocab: &crate::value::MapRef, token: &str) -> Result<Option<f64>, String> {
    let v = vocab.borrow();
    match v.get(token) {
        Some(x) => {
            let id = crate::value::as_num(x).map_err(|_| "tokens: vocabulary values must be numbers (token ids)".to_string())?;
            Ok(Some(id))
        }
        None => Ok(None),
    }
}

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("words", Rc_fn(|a| {
            arity(a, 1, "tokens.words")?;
            let s = arg_str(a, 0, "tokens.words")?;
            Ok(Value::list(tokenize_words(&s, false).into_iter().map(Value::str).collect()))
        })),
        ("characters", Rc_fn(|a| {
            arity(a, 1, "tokens.characters")?;
            Ok(Value::list(arg_str(a, 0, "tokens.characters")?.chars().map(Value::str).collect()))
        })),
        ("encode", Rc_fn(|a| {
            arity(a, 2, "tokens.encode")?;
            let text = arg_str(a, 0, "tokens.encode")?;
            let vocab = arg_map(a, 1, "tokens.encode")?;
            let words = tokenize_words(&text, true);
            let max_len = {
                let v = vocab.borrow();
                v.entries.iter().map(|(k, _)| k.chars().count()).max().unwrap_or(0)
            };
            let mut ids: Vec<Value> = vec![];
            for w in words {
                let mut w: Vec<char> = w.chars().collect();
                let mut consumed_all = false;
                while !w.is_empty() {
                    let whole: String = w.iter().collect();
                    if let Some(id) = vocab_id(&vocab, &whole)? {
                        ids.push(Value::Num(id));
                        consumed_all = true;
                        break;
                    }
                    // greedy longest-prefix match over the vocabulary (subword fallback)
                    let mut matched = false;
                    for len in (1..=w.len().min(max_len)).rev() {
                        let prefix: String = w[..len].iter().collect();
                        if let Some(id) = vocab_id(&vocab, &prefix)? {
                            ids.push(Value::Num(id));
                            w = w[len..].to_vec();
                            matched = true;
                            break;
                        }
                    }
                    if !matched {
                        let unk = vocab_id(&vocab, "<unk>")?.unwrap_or(-1.0);
                        ids.push(Value::Num(unk));
                        break;
                    }
                }
                let _ = consumed_all;
            }
            Ok(Value::list(ids))
        })),
        ("decode", Rc_fn(|a| {
            arity(a, 2, "tokens.decode")?;
            let ids = crate::value::as_list_v(&a[0]).map_err(|e| format!("tokens.decode(): {}", e))?;
            let vocab = arg_map(a, 1, "tokens.decode")?;
            let mut rev: std::collections::HashMap<i64, String> = std::collections::HashMap::new();
            {
                let v = vocab.borrow();
                for (tok, val) in v.entries.iter() {
                    let id = crate::value::as_num(val).map_err(|_| "tokens.decode(): vocabulary values must be numbers".to_string())?;
                    if id.fract() != 0.0 {
                        return Err("tokens.decode(): token ids must be whole numbers".into());
                    }
                    rev.entry(id as i64).or_insert_with(|| tok.clone());
                }
            }
            let mut words = vec![];
            for idv in ids.borrow().iter() {
                let id = crate::value::as_num(idv).map_err(|e| format!("tokens.decode(): {}", e))?;
                if id.fract() != 0.0 {
                    return Err("tokens.decode(): token ids must be whole numbers".into());
                }
                if id == -1.0 {
                    words.push("<unk>".to_string());
                } else {
                    match rev.get(&(id as i64)) {
                        Some(tok) => words.push(tok.clone()),
                        None => return Err(format!("tokens.decode(): id {} is not in the vocabulary", num_display(id))),
                    }
                }
            }
            Ok(Value::str(words.join(" ")))
        })),
        ("train_vocab", Rc_fn(|a| {
            arity(a, 2, "tokens.train_vocab")?;
            let text = arg_str(a, 0, "tokens.train_vocab")?;
            let size = arg_num(a, 1, "tokens.train_vocab")?;
            if size.fract() != 0.0 || size < 1.0 {
                return Err("tokens.train_vocab(): size must be a whole number >= 1".into());
            }
            let mut freq: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            for w in tokenize_words(&text, true) {
                *freq.entry(w).or_insert(0) += 1;
            }
            let mut sorted: Vec<(String, usize)> = freq.into_iter().collect();
            sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let cap = (size as usize).saturating_sub(1);
            let mut vocab = crate::value::OrderedMap::new();
            vocab.set("<unk>".into(), Value::Num(0.0));
            for (i, (word, _)) in sorted.into_iter().take(cap).enumerate() {
                vocab.set(word, Value::Num((i + 1) as f64));
            }
            Ok(Value::map(vocab))
        })),
    ];
    ("tokens".to_string(), crate::modules::module_def("tokens", f))
}

#[allow(non_snake_case)]
fn Rc_fn(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> crate::value::NativeFn {
    std::rc::Rc::new(f)
}
