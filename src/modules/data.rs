// modules/data.rs — files, CSV, datasets and descriptive statistics
use crate::modules::{arg_list, arg_num, arity};
use crate::value::{OrderedMap, Value};

// ---------- CSV core ----------

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = vec![];
    let mut cur = String::new();
    let mut in_quotes = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_quotes {
            if c == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    cur.push('"');
                    i += 1;
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' && cur.is_empty() {
            in_quotes = true;
        } else if c == ',' {
            fields.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
        i += 1;
    }
    fields.push(cur);
    fields
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn cell_to_value(s: &str) -> Value {
    let t = s.trim();
    if t.is_empty() {
        return Value::str("");
    }
    match t.parse::<f64>() {
        Ok(x) => Value::Num(x),
        Err(_) => Value::str(t),
    }
}

fn rows_to_csv(rows: &Value, fname: &str) -> Result<String, String> {
    let rows_l = crate::value::as_list_v(rows).map_err(|e| format!("{}(): rows must be a list of maps — {}", fname, e))?;
    let rows_l = rows_l.borrow();
    let mut header: Vec<String> = vec![];
    let mut maps: Vec<std::rc::Rc<std::cell::RefCell<OrderedMap>>> = vec![];
    for row in rows_l.iter() {
        let m = crate::value::as_map_v(row).map_err(|e| format!("{}(): {}", fname, e))?;
        for k in m.borrow().keys() {
            if !header.contains(&k) {
                header.push(k);
            }
        }
        maps.push(m.clone());
    }
    let mut out = String::new();
    out.push_str(&header.iter().map(|h| csv_escape(h)).collect::<Vec<_>>().join(","));
    out.push('\n');
    for m in &maps {
        let m = m.borrow();
        let cells: Vec<String> = header
            .iter()
            .map(|h| {
                match m.get(h) {
                    Some(Value::Str(s)) => csv_escape(s),
                    Some(Value::Nothing) => String::new(),
                    Some(other) => crate::value::display(other),
                    None => String::new(),
                }
            })
            .collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    Ok(out)
}

// ---------- module ----------

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("load_text", Rc_fn(|a| {
            arity(a, 1, "data.load_text")?;
            let path = crate::modules::arg_str(a, 0, "data.load_text")?;
            std::fs::read_to_string(&path).map(Value::str).map_err(|e| format!("data.load_text(): cannot read '{}': {}", path, e))
        })),
        ("save_text", Rc_fn(|a| {
            arity(a, 2, "data.save_text")?;
            let text = crate::modules::arg_str(a, 0, "data.save_text")?;
            let path = crate::modules::arg_str(a, 1, "data.save_text")?;
            std::fs::write(&path, text).map_err(|e| format!("data.save_text(): cannot write '{}': {}", path, e))?;
            Ok(Value::Nothing)
        })),
        ("append_text", Rc_fn(|a| {
            arity(a, 2, "data.append_text")?;
            let text = crate::modules::arg_str(a, 0, "data.append_text")?;
            let path = crate::modules::arg_str(a, 1, "data.append_text")?;
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)
                .map_err(|e| format!("data.append_text(): cannot open '{}': {}", path, e))?;
            f.write_all(text.as_bytes()).map_err(|e| format!("data.append_text(): cannot write '{}': {}", path, e))?;
            Ok(Value::Nothing)
        })),
        ("load_lines", Rc_fn(|a| {
            arity(a, 1, "data.load_lines")?;
            let path = crate::modules::arg_str(a, 0, "data.load_lines")?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("data.load_lines(): cannot read '{}': {}", path, e))?;
            let mut lines: Vec<Value> = text.lines().map(Value::str).collect();
            while lines.last().map(|v| matches!(v, Value::Str(s) if s.is_empty())).unwrap_or(false) {
                lines.pop();
            }
            Ok(Value::list(lines))
        })),
        ("load_json", Rc_fn(|a| {
            arity(a, 1, "data.load_json")?;
            let path = crate::modules::arg_str(a, 0, "data.load_json")?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("data.load_json(): cannot read '{}': {}", path, e))?;
            crate::json::parse_json(&text)
        })),
        ("save_json", Rc_fn(|a| {
            arity(a, 2, "data.save_json")?;
            let path = crate::modules::arg_str(a, 1, "data.save_json")?;
            let text = crate::json::stringify(&a[0], true)?;
            std::fs::write(&path, text).map_err(|e| format!("data.save_json(): cannot write '{}': {}", path, e))?;
            Ok(Value::Nothing)
        })),
        ("load_csv", Rc_fn(|a| {
            arity(a, 1, "data.load_csv")?;
            let path = crate::modules::arg_str(a, 0, "data.load_csv")?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("data.load_csv(): cannot read '{}': {}", path, e))?;
            let mut lines: Vec<&str> = text.lines().collect();
            while lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
                lines.pop();
            }
            if lines.is_empty() {
                return Ok(Value::list(vec![]));
            }
            let header = parse_csv_line(lines[0]);
            let mut rows = vec![];
            for line in &lines[1..] {
                let cells = parse_csv_line(line);
                let mut m = OrderedMap::new();
                for (i, h) in header.iter().enumerate() {
                    let cell = cells.get(i).cloned().unwrap_or_default();
                    m.set(h.clone(), cell_to_value(&cell));
                }
                rows.push(Value::map(m));
            }
            Ok(Value::list(rows))
        })),
        ("save_csv", Rc_fn(|a| {
            arity(a, 2, "data.save_csv")?;
            let path = crate::modules::arg_str(a, 1, "data.save_csv")?;
            let text = rows_to_csv(&a[0], "data.save_csv")?;
            std::fs::write(&path, text).map_err(|e| format!("data.save_csv(): cannot write '{}': {}", path, e))?;
            Ok(Value::Nothing)
        })),
        ("list_files", Rc_fn(|a| {
            arity(a, 1, "data.list_files")?;
            let path = crate::modules::arg_str(a, 0, "data.list_files")?;
            let entries = std::fs::read_dir(&path).map_err(|e| format!("data.list_files(): cannot open '{}': {}", path, e))?;
            let mut names: Vec<String> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            names.sort();
            Ok(Value::list(names.into_iter().map(Value::str).collect()))
        })),
        ("shuffle", Rc_fn(|a| {
            arity(a, 1, "data.shuffle")?;
            let l = arg_list(a, 0, "data.shuffle")?;
            let mut items = l.borrow().clone();
            let mut rng = crate::rng::Rng::from_time();
            crate::rng::shuffle_slice(&mut items, &mut rng);
            Ok(Value::list(items))
        })),
        ("split_dataset", Rc_fn(|a| {
            arity(a, 2, "data.split_dataset")?;
            let rows = arg_list(a, 0, "data.split_dataset")?;
            let ratio = arg_num(a, 1, "data.split_dataset")?;
            if !(0.0..=1.0).contains(&ratio) {
                return Err("data.split_dataset(): the ratio must be between 0 and 1 (train fraction)".into());
            }
            let mut items = rows.borrow().clone();
            let mut rng = crate::rng::Rng::from_time();
            crate::rng::shuffle_slice(&mut items, &mut rng);
            let n_train = ((items.len() as f64) * ratio).round() as usize;
            let train = items[..n_train].to_vec();
            let test = items[n_train..].to_vec();
            Ok(Value::list(vec![Value::list(train), Value::list(test)]))
        })),
        ("head", Rc_fn(|a| {
            arity(a, 2, "data.head")?;
            let l = arg_list(a, 0, "data.head")?;
            let n = arg_num(a, 1, "data.head")?;
            if n.fract() != 0.0 || n < 0.0 {
                return Err("data.head(): n must be a whole number >= 0".into());
            }
            let l = l.borrow();
            let take = (n as usize).min(l.len());
            Ok(Value::list(l[..take].to_vec()))
        })),
        ("summarize", Rc_fn(|a| {
            arity(a, 1, "data.summarize")?;
            let nums = crate::modules::collect_nums(a, "data.summarize")?;
            if nums.is_empty() {
                return Err("data.summarize(): of an empty collection".into());
            }
            let n = nums.len() as f64;
            let sum: f64 = nums.iter().sum();
            let mean = sum / n;
            let mut sorted = nums.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let median = if sorted.len() % 2 == 1 {
                sorted[sorted.len() / 2]
            } else {
                (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
            };
            let variance = nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
            let mut m = OrderedMap::new();
            m.set("count".into(), Value::Num(n));
            m.set("sum".into(), Value::Num(sum));
            m.set("mean".into(), Value::Num(mean));
            m.set("median".into(), Value::Num(median));
            m.set("min".into(), Value::Num(*sorted.first().unwrap()));
            m.set("max".into(), Value::Num(*sorted.last().unwrap()));
            m.set("variance".into(), Value::Num(variance));
            m.set("stdev".into(), Value::Num(variance.sqrt()));
            Ok(Value::map(m))
        })),
    ];
    ("data".to_string(), crate::modules::module_def("data", f))
}

#[allow(non_snake_case)]
fn Rc_fn(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> crate::value::NativeFn {
    std::rc::Rc::new(f)
}
