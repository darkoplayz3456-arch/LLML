// modules/model.rs — tiny language models & linear regression (deterministic, educational)
use std::collections::HashMap;

use crate::modules::{arg_map, arg_model, arg_num, arg_str, arity, Rc_fn};
use crate::modules::tokens::tokenize_words;
use crate::value::{as_num, type_name, Model, ModelData, Value};

fn untrained(kind: &str) -> ModelData {
    match kind {
        "tiny-lm" => ModelData::TinyLm { vocab: HashMap::new(), next: HashMap::new(), unigram: HashMap::new(), total: 0, loss: 0.0 },
        _ => ModelData::Linear { slope: 0.0, intercept: 0.0, mse: 0.0, r2: 0.0, trained: false },
    }
}

fn word_from_id(vocab: &HashMap<String, usize>, id: usize) -> Option<String> {
    vocab.iter().find(|(_, &v)| v == id).map(|(w, _)| w.clone())
}

fn train_tinylm(docs: &[String]) -> Result<ModelData, String> {
    let mut freq: HashMap<String, usize> = HashMap::new();
    let mut tokenized: Vec<Vec<String>> = vec![];
    for doc in docs {
        let words = tokenize_words(doc, true);
        for w in &words {
            *freq.entry(w.clone()).or_insert(0) += 1;
        }
        tokenized.push(words);
    }
    if freq.is_empty() {
        return Err("model.train(): the training text has no words".into());
    }
    // deterministic vocabulary: alphabetical order
    let mut words: Vec<String> = freq.keys().cloned().collect();
    words.sort();
    let vocab: HashMap<String, usize> = words.iter().enumerate().map(|(i, w)| (w.clone(), i)).collect();

    let mut unigram: HashMap<usize, usize> = HashMap::new();
    let mut next: HashMap<usize, HashMap<usize, usize>> = HashMap::new();
    let mut total = 0usize;
    for words in &tokenized {
        let ids: Vec<usize> = words.iter().map(|w| vocab[w]).collect();
        for id in &ids {
            *unigram.entry(*id).or_insert(0) += 1;
            total += 1;
        }
        for pair in ids.windows(2) {
            *next.entry(pair[0]).or_default().entry(pair[1]).or_insert(0) += 1;
        }
    }
    // cross-entropy of observed bigrams (backoff to unigram probability)
    let mut num = 0.0;
    let mut den = 0.0;
    for (w1, entries) in &next {
        let c1 = unigram.get(w1).copied().unwrap_or(0) as f64;
        for (_w2, c) in entries {
            let p = if c1 > 0.0 { *c as f64 / c1 } else { 0.0 };
            if p > 0.0 {
                num += (*c as f64) * (-p.ln());
                den += *c as f64;
            }
        }
    }
    let loss = if den > 0.0 { num / den } else { 0.0 };
    let next: HashMap<usize, Vec<(usize, usize)>> = next.into_iter().map(|(k, m)| (k, m.into_iter().collect())).collect();
    Ok(ModelData::TinyLm { vocab, next, unigram, total, loss })
}

fn train_linear(xs: &[f64], ys: &[f64]) -> Result<ModelData, String> {
    if xs.len() != ys.len() {
        return Err(format!("model.train(): xs and ys must be the same length ({} vs {})", xs.len(), ys.len()));
    }
    if xs.len() < 2 {
        return Err("model.train(): a linear model needs at least 2 data points".into());
    }
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    for (x, y) in xs.iter().zip(ys.iter()) {
        sxy += (x - mx) * (y - my);
        sxx += (x - mx).powi(2);
    }
    if sxx == 0.0 {
        return Err("model.train(): the x values must vary — all points have the same x".into());
    }
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let sstot: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    let ssres: f64 = xs.iter().zip(ys.iter()).map(|(x, y)| (y - (slope * x + intercept)).powi(2)).sum();
    let mse = ssres / n;
    let r2 = if sstot > 0.0 { 1.0 - ssres / sstot } else { 0.0 };
    Ok(ModelData::Linear { slope, intercept, mse, r2, trained: true })
}

fn generate_tinylm(data: &ModelData, prompt: &str, max_tokens: usize) -> Result<String, String> {
    let (vocab, next, unigram) = match data {
        ModelData::TinyLm { vocab, next, unigram, .. } => (vocab, next, unigram),
        _ => return Err("model.generate(): works on tiny-lm models — linear models use model.predict()".into()),
    };
    if vocab.is_empty() {
        return Err("model.generate(): the model has not been trained yet — call model.train() first".into());
    }
    let prompt_words = tokenize_words(prompt, true);
    // starting word: last known prompt word, else the most frequent vocabulary word
    let mut cur: Option<usize> = None;
    for w in prompt_words.iter().rev() {
        if let Some(&id) = vocab.get(w) {
            cur = Some(id);
            break;
        }
    }
    let start = match cur {
        Some(id) => id,
        None => {
            let best = unigram.iter().max_by_key(|(id, c)| (**c, std::cmp::Reverse(**id)));
            match best {
                Some((id, _)) => *id,
                None => return Err("model.generate(): the model vocabulary is empty".into()),
            }
        }
    };
    let mut out: Vec<String> = prompt_words.clone();
    if out.is_empty() {
        if let Some(w) = word_from_id(vocab, start) {
            out.push(w);
        }
    }
    let mut cur_id = start;
    for _ in 0..max_tokens {
        let entries = match next.get(&cur_id) {
            Some(e) if !e.is_empty() => e,
            _ => break,
        };
        // deterministic: highest count, alphabetical tie-break
        let mut best: Option<(usize, usize)> = None;
        for (w2, c) in entries {
            best = match best {
                Some((bw, bc)) if !(c > &bc || (c == &bc && w2 < &bw)) => best,
                _ => Some((*w2, *c)),
            };
        }
        match best {
            Some((w2, _)) => {
                if let Some(w) = word_from_id(vocab, w2) {
                    out.push(w);
                }
                cur_id = w2;
            }
            None => break,
        }
    }
    Ok(out.join(" "))
}

fn model_to_json(m: &Model) -> Result<String, String> {
    let mut obj = crate::value::OrderedMap::new();
    obj.set("kind".into(), Value::str(&m.kind));
    obj.set("name".into(), Value::str(&m.name));
    let data = m.data.borrow();
    match &*data {
        ModelData::TinyLm { vocab, next, unigram, total, loss } => {
            let mut vmap = crate::value::OrderedMap::new();
            let mut words: Vec<&String> = vocab.keys().collect();
            words.sort();
            for w in words {
                vmap.set(w.clone(), Value::Num(vocab[w] as f64));
            }
            obj.set("vocab".into(), Value::map(vmap));
            let mut nexts = vec![];
            let mut keys: Vec<usize> = next.keys().cloned().collect();
            keys.sort();
            for w1 in keys {
                let mut pair = crate::value::OrderedMap::new();
                let mut entries: Vec<(usize, usize)> = next[&w1].clone();
                entries.sort();
                let mut arr = vec![];
                for (w2, c) in entries {
                    let mut e = crate::value::OrderedMap::new();
                    e.set("w".into(), Value::Num(w2 as f64));
                    e.set("c".into(), Value::Num(c as f64));
                    arr.push(Value::map(e));
                }
                pair.set("w1".into(), Value::Num(w1 as f64));
                pair.set("next".into(), Value::list(arr));
                nexts.push(Value::map(pair));
            }
            obj.set("next".into(), Value::list(nexts));
            let mut uni = vec![];
            let mut ukeys: Vec<usize> = unigram.keys().cloned().collect();
            ukeys.sort();
            for id in ukeys {
                let mut e = crate::value::OrderedMap::new();
                e.set("id".into(), Value::Num(id as f64));
                e.set("c".into(), Value::Num(unigram[&id] as f64));
                uni.push(Value::map(e));
            }
            obj.set("unigram".into(), Value::list(uni));
            obj.set("total".into(), Value::Num(*total as f64));
            obj.set("loss".into(), Value::Num(*loss));
        }
        ModelData::Linear { slope, intercept, mse, r2, trained } => {
            obj.set("slope".into(), Value::Num(*slope));
            obj.set("intercept".into(), Value::Num(*intercept));
            obj.set("mse".into(), Value::Num(*mse));
            obj.set("r2".into(), Value::Num(*r2));
            obj.set("trained".into(), Value::Bool(*trained));
        }
    }
    crate::json::stringify(&Value::map(obj), true)
}

fn model_from_json(v: &Value) -> Result<Model, String> {
    let m = crate::value::as_map_v(v).map_err(|_| "model.load(): the file is not a saved LLML model".to_string())?;
    let m = m.borrow();
    let kind = match m.get("kind") {
        Some(Value::Str(s)) => (**s).clone(),
        _ => return Err("model.load(): missing 'kind'".into()),
    };
    let name = match m.get("name") {
        Some(Value::Str(s)) => (**s).clone(),
        _ => "model".to_string(),
    };
    let data = match kind.as_str() {
        "tiny-lm" => {
            let vocab = match m.get("vocab") {
                Some(Value::Map(v)) => {
                    let v = v.borrow();
                    let mut out = HashMap::new();
                    for (w, idv) in v.entries.iter() {
                        let id = as_num(idv)? as usize;
                        out.insert(w.clone(), id);
                    }
                    out
                }
                _ => return Err("model.load(): missing 'vocab'".into()),
            };
            let mut next: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
            if let Some(Value::List(rows)) = m.get("next") {
                for row in rows.borrow().iter() {
                    if let Value::Map(r) = row {
                        let w1 = as_num(r.borrow().get("w1").ok_or("model.load(): bad 'next' row")?)? as usize;
                        let mut entries = vec![];
                        if let Some(Value::List(arr)) = r.borrow().get("next") {
                            for e in arr.borrow().iter() {
                                if let Value::Map(e) = e {
                                    let w2 = as_num(e.borrow().get("w").ok_or("model.load(): bad 'next' entry")?)? as usize;
                                    let c = as_num(e.borrow().get("c").ok_or("model.load(): bad 'next' entry")?)? as usize;
                                    entries.push((w2, c));
                                }
                            }
                        }
                        next.insert(w1, entries);
                    }
                }
            }
            let mut unigram: HashMap<usize, usize> = HashMap::new();
            if let Some(Value::List(rows)) = m.get("unigram") {
                for row in rows.borrow().iter() {
                    if let Value::Map(r) = row {
                        let id = as_num(r.borrow().get("id").ok_or("model.load(): bad 'unigram' row")?)? as usize;
                        let c = as_num(r.borrow().get("c").ok_or("model.load(): bad 'unigram' row")?)? as usize;
                        unigram.insert(id, c);
                    }
                }
            }
            let total = match m.get("total") {
                Some(x) => as_num(x)? as usize,
                None => 0,
            };
            let loss = match m.get("loss") {
                Some(x) => as_num(x)?,
                None => 0.0,
            };
            ModelData::TinyLm { vocab, next, unigram, total, loss }
        }
        "linear" => {
            let g = |k: &str| -> Result<f64, String> {
                match m.get(k) {
                    Some(x) => as_num(x),
                    None => Err(format!("model.load(): missing '{}'", k)),
                }
            };
            let trained = match m.get("trained") {
                Some(Value::Bool(b)) => *b,
                _ => false,
            };
            ModelData::Linear { slope: g("slope")?, intercept: g("intercept")?, mse: g("mse")?, r2: g("r2")?, trained }
        }
        other => return Err(format!("model.load(): unknown model kind '{}'", other)),
    };
    Ok(Model { kind, name, data: std::rc::Rc::new(std::cell::RefCell::new(data)) })
}

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("create", Rc_fn(|a| {
            if a.is_empty() || a.len() > 2 {
                return Err("model.create() expects 1 or 2 arguments — model.create(name, config?)".into());
            }
            let name = arg_str(a, 0, "model.create")?;
            let kind = if a.len() == 2 {
                let cfg = arg_map(a, 1, "model.create")?;
                let cfg = cfg.borrow();
                match cfg.get("type") {
                    Some(Value::Str(s)) => (**s).clone(),
                    Some(other) => return Err(format!("model.create(): config 'type' must be a string — got a {}", type_name(other))),
                    None => "tiny-lm".to_string(),
                }
            } else {
                "tiny-lm".to_string()
            };
            if kind != "tiny-lm" && kind != "linear" {
                return Err(format!("model.create(): unknown model type '{}' — use 'tiny-lm' or 'linear'", kind));
            }
            let data = untrained(&kind);
            Ok(Value::Model(Model { kind, name, data: std::rc::Rc::new(std::cell::RefCell::new(data)) }))
        })),
        ("train", Rc_fn(|a| {
            arity(a, 2, "model.train")?;
            let m = arg_model(a, 0, "model.train")?;
            let new_data = match m.kind.as_str() {
                "tiny-lm" => {
                    let docs: Vec<String> = match &a[1] {
                        Value::Str(s) => vec![(**s).clone()],
                        Value::List(l) => {
                            let l = l.borrow();
                            let mut docs = vec![];
                            for item in l.iter() {
                                docs.push(crate::value::as_str_v(item).map_err(|e| format!("model.train(): {}", e))?);
                            }
                            docs
                        }
                        other => return Err(format!("model.train(): a tiny-lm trains on text — a string or list of strings, got a {}", type_name(other))),
                    };
                    train_tinylm(&docs)?
                }
                "linear" => {
                    let cfg = crate::value::as_map_v(&a[1]).map_err(|e| format!("model.train(): a linear model trains on a map {{xs: [...], ys: [...]}} — {}", e))?;
                    let cfg = cfg.borrow();
                    let xs = match cfg.get("xs") {
                        Some(v) => crate::modules::collect_nums(&[v.clone()], "model.train")?,
                        None => return Err("model.train(): the training data needs an 'xs' list of numbers".into()),
                    };
                    let ys = match cfg.get("ys") {
                        Some(v) => crate::modules::collect_nums(&[v.clone()], "model.train")?,
                        None => return Err("model.train(): the training data needs a 'ys' list of numbers".into()),
                    };
                    train_linear(&xs, &ys)?
                }
                other => return Err(format!("model.train(): unknown model type '{}'", other)),
            };
            *m.data.borrow_mut() = new_data;
            Ok(Value::Nothing)
        })),
        ("generate", Rc_fn(|a| {
            if a.len() < 2 || a.len() > 3 {
                return Err("model.generate() expects 2 or 3 arguments — model.generate(model, prompt, max_tokens?)".into());
            }
            let m = arg_model(a, 0, "model.generate")?;
            let prompt = arg_str(a, 1, "model.generate")?;
            let max_tokens = if a.len() == 3 {
                let n = arg_num(a, 2, "model.generate")?;
                if n.fract() != 0.0 || n < 0.0 {
                    return Err("model.generate(): max_tokens must be a whole number >= 0".into());
                }
                n as usize
            } else {
                20
            };
            let data = m.data.borrow();
            generate_tinylm(&data, &prompt, max_tokens).map(Value::str)
        })),
        ("predict", Rc_fn(|a| {
            arity(a, 2, "model.predict")?;
            let m = arg_model(a, 0, "model.predict")?;
            let data = m.data.borrow();
            let (slope, intercept, trained) = match &*data {
                ModelData::Linear { slope, intercept, trained, .. } => (*slope, *intercept, *trained),
                _ => return Err("model.predict(): works on linear models — tiny-lm models use model.generate()".into()),
            };
            if !trained {
                return Err("model.predict(): the model has not been trained yet — call model.train() first".into());
            }
            match &a[1] {
                Value::Num(x) => Ok(Value::Num(slope * x + intercept)),
                Value::List(l) => {
                    let l = l.borrow();
                    let mut out = vec![];
                    for item in l.iter() {
                        let x = as_num(item).map_err(|e| format!("model.predict(): {}", e))?;
                        out.push(Value::Num(slope * x + intercept));
                    }
                    Ok(Value::list(out))
                }
                other => Err(format!("model.predict(): predict a number or a list of numbers — got a {}", type_name(other))),
            }
        })),
        ("loss", Rc_fn(|a| {
            arity(a, 1, "model.loss")?;
            let m = arg_model(a, 0, "model.loss")?;
            let data = m.data.borrow();
            match &*data {
                ModelData::TinyLm { total, loss, .. } => {
                    if *total == 0 {
                        return Err("model.loss(): the model has not been trained yet — call model.train() first".into());
                    }
                    Ok(Value::Num(*loss))
                }
                ModelData::Linear { trained, mse, .. } => {
                    if !trained {
                        return Err("model.loss(): the model has not been trained yet — call model.train() first".into());
                    }
                    Ok(Value::Num(*mse))
                }
            }
        })),
        ("save", Rc_fn(|a| {
            arity(a, 2, "model.save")?;
            let m = arg_model(a, 0, "model.save")?;
            let path = arg_str(a, 1, "model.save")?;
            let text = model_to_json(&m)?;
            std::fs::write(&path, text).map_err(|e| format!("model.save(): cannot write '{}': {}", path, e))?;
            Ok(Value::Nothing)
        })),
        ("load", Rc_fn(|a| {
            arity(a, 1, "model.load")?;
            let path = arg_str(a, 0, "model.load")?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("model.load(): cannot read '{}': {}", path, e))?;
            let v = crate::json::parse_json(&text).map_err(|e| format!("model.load(): {}", e))?;
            Ok(Value::Model(model_from_json(&v)?))
        })),
        ("info", Rc_fn(|a| {
            arity(a, 1, "model.info")?;
            let m = arg_model(a, 0, "model.info")?;
            let data = m.data.borrow();
            let mut out = crate::value::OrderedMap::new();
            out.set("name".into(), Value::str(&m.name));
            out.set("type".into(), Value::str(&m.kind));
            match &*data {
                ModelData::TinyLm { vocab, next, total, loss, .. } => {
                    out.set("trained".into(), Value::Bool(*total > 0));
                    out.set("vocab_size".into(), Value::Num(vocab.len() as f64));
                    out.set("bigram_sources".into(), Value::Num(next.len() as f64));
                    out.set("total_tokens".into(), Value::Num(*total as f64));
                    out.set("loss".into(), Value::Num(*loss));
                }
                ModelData::Linear { slope, intercept, mse, r2, trained } => {
                    out.set("trained".into(), Value::Bool(*trained));
                    out.set("slope".into(), Value::Num(*slope));
                    out.set("intercept".into(), Value::Num(*intercept));
                    out.set("mse".into(), Value::Num(*mse));
                    out.set("r2".into(), Value::Num(*r2));
                }
            }
            Ok(Value::map(out))
        })),
    ];
    ("model".to_string(), crate::modules::module_def("model", f))
}
