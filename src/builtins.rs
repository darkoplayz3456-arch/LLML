// builtins.rs — global (non-module) builtin functions
use std::collections::HashMap;

use crate::modules;
use crate::value::*;

pub fn make_globals() -> HashMap<String, Value> {
    let mut g: HashMap<String, Value> = HashMap::new();

    let reg = |g: &mut HashMap<String, Value>, name: &str, f: fn(&[Value]) -> Result<Value, String>| {
        g.insert(name.to_string(), Value::native(name, f));
    };

    reg(&mut g, "len", b_len);
    reg(&mut g, "type", b_type);
    reg(&mut g, "str", b_str);
    reg(&mut g, "num", b_num);
    reg(&mut g, "int", b_int);
    reg(&mut g, "round", b_round);
    reg(&mut g, "abs", b_abs);
    reg(&mut g, "floor", b_floor);
    reg(&mut g, "ceil", b_ceil);
    reg(&mut g, "min", b_min);
    reg(&mut g, "max", b_max);
    reg(&mut g, "sum", b_sum);
    reg(&mut g, "range", b_range);
    reg(&mut g, "push", b_push);
    reg(&mut g, "pop", b_pop);
    reg(&mut g, "insert", b_insert);
    reg(&mut g, "remove", b_remove);
    reg(&mut g, "keys", b_keys);
    reg(&mut g, "values", b_values);
    reg(&mut g, "has", b_has);
    reg(&mut g, "delete", b_delete);
    reg(&mut g, "join", b_join);
    reg(&mut g, "split", b_split);
    reg(&mut g, "replace", b_replace);
    reg(&mut g, "upper", b_upper);
    reg(&mut g, "lower", b_lower);
    reg(&mut g, "trim", b_trim);
    reg(&mut g, "slice", b_slice);
    reg(&mut g, "find", b_find);
    reg(&mut g, "sort", b_sort);
    reg(&mut g, "reverse", b_reverse);
    reg(&mut g, "assert", b_assert);
    reg(&mut g, "char", b_char);
    reg(&mut g, "code", b_code);

    for (name, module_value) in modules::all_modules() {
        g.insert(name, module_value);
    }

    g
}

// ----- helpers -----

fn collect_nums(args: &[Value], fname: &str) -> Result<Vec<f64>, String> {
    if args.len() == 1 {
        match &args[0] {
            Value::List(l) => {
                let l = l.borrow();
                let mut out = vec![];
                for v in l.iter() {
                    out.push(as_num(v).map_err(|e| format!("{}(): {}", fname, e))?);
                }
                return Ok(out);
            }
            Value::Tensor(t) => return Ok(t.data.clone()),
            _ => {}
        }
    }
    let mut out = vec![];
    for v in args {
        out.push(as_num(v).map_err(|e| format!("{}(): {}", fname, e))?);
    }
    Ok(out)
}

fn norm_range(start: f64, end: Option<f64>, len: usize, fname: &str) -> Result<(usize, usize), String> {
    crate::value::norm_range(start, end, len, fname)
}

// ----- builtin functions -----

fn b_len(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("len() expects 1 argument".into());
    }
    Ok(Value::Num(match &args[0] {
        Value::Str(s) => s.chars().count() as f64,
        Value::List(l) => l.borrow().len() as f64,
        Value::Map(m) => m.borrow().entries.len() as f64,
        Value::Tensor(t) => t.data.len() as f64,
        other => return Err(format!("len() works on strings, lists, maps and tensors — got a {}", type_name(other))),
    }))
}

fn b_type(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("type() expects 1 argument".into());
    }
    Ok(Value::str(type_name(&args[0])))
}

fn b_str(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("str() expects 1 argument".into());
    }
    Ok(Value::str(display(&args[0])))
}

fn b_num(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("num() expects 1 argument".into());
    }
    Ok(Value::Num(match &args[0] {
        Value::Num(x) => *x,
        Value::Bool(b) => if *b { 1.0 } else { 0.0 },
        Value::Str(s) => s
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("num() cannot convert \"{}\" to a number", s))?,
        other => return Err(format!("num() cannot convert a {} to a number", type_name(other))),
    }))
}

fn b_int(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("int() expects 1 argument".into());
    }
    Ok(Value::Num(match &args[0] {
        Value::Num(x) => x.floor(),
        Value::Bool(b) => if *b { 1.0 } else { 0.0 },
        Value::Str(s) => s
            .trim()
            .parse::<f64>()
            .map(|x| x.floor())
            .map_err(|_| format!("int() cannot convert \"{}\" to a number", s))?,
        other => return Err(format!("int() cannot convert a {} to a number", type_name(other))),
    }))
}

fn b_round(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() || args.len() > 2 {
        return Err("round() expects 1 or 2 arguments — round(x, digits)".into());
    }
    let x = as_num(&args[0]).map_err(|e| format!("round(): {}", e))?;
    let digits = if args.len() == 2 {
        as_num(&args[1]).map_err(|e| format!("round(): {}", e))?.floor().clamp(0.0, 15.0) as usize
    } else {
        0
    };
    let text = format!("{:.*}", digits, x);
    Ok(Value::Num(text.parse().unwrap_or(x)))
}

fn b_abs(args: &[Value]) -> Result<Value, String> {
    Ok(Value::Num(as_num(args.first().ok_or("abs() expects 1 argument")?).map_err(|e| format!("abs(): {}", e))?.abs()))
}

fn b_floor(args: &[Value]) -> Result<Value, String> {
    Ok(Value::Num(as_num(args.first().ok_or("floor() expects 1 argument")?).map_err(|e| format!("floor(): {}", e))?.floor()))
}

fn b_ceil(args: &[Value]) -> Result<Value, String> {
    Ok(Value::Num(as_num(args.first().ok_or("ceil() expects 1 argument")?).map_err(|e| format!("ceil(): {}", e))?.ceil()))
}

fn b_min(args: &[Value]) -> Result<Value, String> {
    let nums = collect_nums(args, "min")?;
    let best = nums.into_iter().reduce(f64::min).ok_or("min() of an empty collection")?;
    Ok(Value::Num(best))
}

fn b_max(args: &[Value]) -> Result<Value, String> {
    let nums = collect_nums(args, "max")?;
    let best = nums.into_iter().reduce(f64::max).ok_or("max() of an empty collection")?;
    Ok(Value::Num(best))
}

fn b_sum(args: &[Value]) -> Result<Value, String> {
    let nums = collect_nums(args, "sum")?;
    Ok(Value::Num(nums.iter().sum()))
}

fn b_range(args: &[Value]) -> Result<Value, String> {
    let nums = collect_nums(args, "range")?;
    let (a, b, step) = match nums.len() {
        1 => (0.0, nums[0], 1.0),
        2 => (nums[0], nums[1], if nums[0] <= nums[1] { 1.0 } else { -1.0 }),
        3 => (nums[0], nums[1], nums[2]),
        _ => return Err("range() expects 1 to 3 arguments — range(n), range(a, b) or range(a, b, step)".into()),
    };
    if step == 0.0 {
        return Err("range(): step cannot be 0".into());
    }
    let mut out = vec![];
    let mut x = a;
    // range(n) yields n items starting at 0; range(a, b) is inclusive on both ends.
    if nums.len() == 1 {
        for _ in 0..b.floor().max(0.0) as i64 {
            out.push(Value::Num(x));
            x += step;
        }
    } else {
        let count = (((b - a) / step).abs() + 1.0).floor();
        if count > 10_000_000.0 {
            return Err("range() would create more than 10,000,000 items".into());
        }
        while (step > 0.0 && x <= b) || (step < 0.0 && x >= b) {
            out.push(Value::Num(x));
            x += step;
        }
    }
    Ok(Value::list(out))
}

fn b_push(args: &[Value]) -> Result<Value, String> {
    if args.len() < 2 {
        return Err("push() expects 2 or more arguments — push(list, value)".into());
    }
    let l = as_list_v(&args[0]).map_err(|e| format!("push(): {}", e))?;
    for v in &args[1..] {
        l.borrow_mut().push(v.clone());
    }
    Ok(args[0].clone())
}

fn b_pop(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("pop() expects 1 argument".into());
    }
    let l = as_list_v(&args[0]).map_err(|e| format!("pop(): {}", e))?;
    let popped = l.borrow_mut().pop();
    popped.ok_or_else(|| "pop(): cannot pop from an empty list".to_string())
}

fn b_insert(args: &[Value]) -> Result<Value, String> {
    if args.len() != 3 {
        return Err("insert() expects 3 arguments — insert(list, index, value)".into());
    }
    let l = as_list_v(&args[0]).map_err(|e| format!("insert(): {}", e))?;
    let i = as_num(&args[1]).map_err(|e| format!("insert(): {}", e))?;
    let pos = as_insert_pos(i, l.borrow().len()).map_err(|e| format!("insert(): {}", e))?;
    l.borrow_mut().insert(pos, args[2].clone());
    Ok(args[0].clone())
}

fn b_remove(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("remove() expects 2 arguments — remove(list, index)".into());
    }
    let l = as_list_v(&args[0]).map_err(|e| format!("remove(): {}", e))?;
    let i = as_num(&args[1]).map_err(|e| format!("remove(): {}", e))?;
    let pos = as_index(i, l.borrow().len(), "remove index").map_err(|e| format!("remove(): {}", e))?;
    let removed = l.borrow_mut().remove(pos);
    Ok(removed)
}

fn b_keys(args: &[Value]) -> Result<Value, String> {
    let m = as_map_v(args.first().ok_or("keys() expects 1 argument")?).map_err(|e| format!("keys(): {}", e))?;
    let m = m.borrow();
    Ok(Value::list(m.keys().into_iter().map(Value::str).collect()))
}

fn b_values(args: &[Value]) -> Result<Value, String> {
    let m = as_map_v(args.first().ok_or("values() expects 1 argument")?).map_err(|e| format!("values(): {}", e))?;
    let m = m.borrow();
    Ok(Value::list(m.entries.iter().map(|(_, v)| v.clone()).collect()))
}

fn b_has(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("has() expects 2 arguments — has(map, key)".into());
    }
    let m = as_map_v(&args[0]).map_err(|e| format!("has(): {}", e))?;
    let k = as_str_v(&args[1]).map_err(|e| format!("has(): map keys must be strings ({})", e))?;
    let found = m.borrow().get(&k).is_some();
    Ok(Value::Bool(found))
}

fn b_delete(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("delete() expects 2 arguments — delete(map, key)".into());
    }
    let m = as_map_v(&args[0]).map_err(|e| format!("delete(): {}", e))?;
    let k = as_str_v(&args[1]).map_err(|e| format!("delete(): map keys must be strings ({})", e))?;
    let removed = m.borrow_mut().remove(&k);
    Ok(Value::Bool(removed.is_some()))
}

fn b_join(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("join() expects 2 arguments — join(list, separator)".into());
    }
    let l = as_list_v(&args[0]).map_err(|e| format!("join(): {}", e))?;
    let sep = as_str_v(&args[1]).map_err(|e| format!("join(): {}", e))?;
    let l = l.borrow();
    let parts: Vec<String> = l.iter().map(display).collect();
    Ok(Value::str(parts.join(&sep)))
}

fn b_split(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("split() expects 2 arguments — split(text, separator)".into());
    }
    let s = as_str_v(&args[0]).map_err(|e| format!("split(): {}", e))?;
    let sep = as_str_v(&args[1]).map_err(|e| format!("split(): {}", e))?;
    if sep.is_empty() {
        return Ok(Value::list(s.chars().map(Value::str).collect()));
    }
    Ok(Value::list(s.split(&sep).map(Value::str).collect()))
}

fn b_replace(args: &[Value]) -> Result<Value, String> {
    if args.len() != 3 {
        return Err("replace() expects 3 arguments — replace(text, search, replacement)".into());
    }
    let s = as_str_v(&args[0]).map_err(|e| format!("replace(): {}", e))?;
    let a = as_str_v(&args[1]).map_err(|e| format!("replace(): {}", e))?;
    let b = as_str_v(&args[2]).map_err(|e| format!("replace(): {}", e))?;
    if a.is_empty() {
        return Err("replace(): search cannot be empty".into());
    }
    Ok(Value::str(s.replace(&a, &b)))
}

fn b_upper(args: &[Value]) -> Result<Value, String> {
    Ok(Value::str(as_str_v(args.first().ok_or("upper() expects 1 argument")?).map_err(|e| format!("upper(): {}", e))?.to_uppercase()))
}

fn b_lower(args: &[Value]) -> Result<Value, String> {
    Ok(Value::str(as_str_v(args.first().ok_or("lower() expects 1 argument")?).map_err(|e| format!("lower(): {}", e))?.to_lowercase()))
}

fn b_trim(args: &[Value]) -> Result<Value, String> {
    Ok(Value::str(as_str_v(args.first().ok_or("trim() expects 1 argument")?).map_err(|e| format!("trim(): {}", e))?.trim().to_string()))
}

fn b_slice(args: &[Value]) -> Result<Value, String> {
    if args.len() < 2 || args.len() > 3 {
        return Err("slice() expects 2 or 3 arguments — slice(x, start, end)".into());
    }
    let start = as_num(&args[1]).map_err(|e| format!("slice(): {}", e))?;
    let end = if args.len() == 3 { Some(as_num(&args[2]).map_err(|e| format!("slice(): {}", e))?) } else { None };
    match &args[0] {
        Value::List(l) => {
            let l = l.borrow();
            let (s, e) = norm_range(start, end, l.len(), "slice")?;
            Ok(Value::list(l[s..e].to_vec()))
        }
        Value::Str(t) => {
            let chars: Vec<char> = t.chars().collect();
            let (s, e) = norm_range(start, end, chars.len(), "slice")?;
            Ok(Value::str(chars[s..e].iter().collect::<String>()))
        }
        other => Err(format!("slice(): works on lists and strings — got a {}", type_name(other))),
    }
}

fn b_find(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("find() expects 2 arguments — find(haystack, needle)".into());
    }
    match (&args[0], &args[1]) {
        (Value::Str(h), Value::Str(n)) => {
            let idx = h.find(n.as_str()).map(|b| h[..b].chars().count());
            Ok(Value::Num(idx.map(|i| i as f64).unwrap_or(-1.0)))
        }
        (Value::List(l), needle) => {
            let l = l.borrow();
            let idx = l.iter().position(|v| equals(v, needle));
            Ok(Value::Num(idx.map(|i| i as f64).unwrap_or(-1.0)))
        }
        (a, _) => Err(format!("find(): works on strings and lists — got a {}", type_name(a))),
    }
}

fn b_sort(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() || args.len() > 2 {
        return Err("sort() expects 1 or 2 arguments — sort(list, descending?)".into());
    }
    let l = as_list_v(&args[0]).map_err(|e| format!("sort(): {}", e))?;
    let desc = if args.len() == 2 {
        match &args[1] {
            Value::Bool(b) => *b,
            other => return Err(format!("sort(): the second argument must be true or false — got a {}", type_name(other))),
        }
    } else {
        false
    };
    let mut items: Vec<Value> = l.borrow().clone();
    let all_num = items.iter().all(|v| matches!(v, Value::Num(_)));
    let all_str = items.iter().all(|v| matches!(v, Value::Str(_)));
    if all_num {
        items.sort_by(|a, b| {
            let x = as_num(a).unwrap_or(0.0);
            let y = as_num(b).unwrap_or(0.0);
            x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
        });
    } else if all_str {
        items.sort_by(|a, b| as_str_v(a).unwrap_or_default().cmp(&as_str_v(b).unwrap_or_default()));
    } else {
        return Err("sort(): all items must be numbers, or all must be strings — mixed lists cannot be sorted".into());
    }
    if desc {
        items.reverse();
    }
    Ok(Value::list(items))
}

fn b_reverse(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err("reverse() expects 1 argument".into());
    }
    match &args[0] {
        Value::List(l) => {
            let mut items = l.borrow().clone();
            items.reverse();
            Ok(Value::list(items))
        }
        Value::Str(t) => Ok(Value::str(t.chars().rev().collect::<String>())),
        other => Err(format!("reverse(): works on lists and strings — got a {}", type_name(other))),
    }
}

fn b_assert(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() || args.len() > 2 {
        return Err("assert() expects 1 or 2 arguments — assert(condition, message?)".into());
    }
    if truthy(&args[0]) {
        Ok(Value::Nothing)
    } else {
        match args.get(1) {
            Some(msg) => Err(format!("assertion failed: {}", display(msg))),
            None => Err("assertion failed".into()),
        }
    }
}

fn b_char(args: &[Value]) -> Result<Value, String> {
    let n = as_num(args.first().ok_or("char() expects 1 argument")?).map_err(|e| format!("char(): {}", e))?;
    if n.fract() != 0.0 || n < 0.0 || n > 1_114_111.0 {
        return Err(format!("char(): {} is not a valid character code", num_display(n)));
    }
    let ch = char::from_u32(n as u32).ok_or_else(|| format!("char(): {} is not a valid character code", num_display(n)))?;
    Ok(Value::str(ch.to_string()))
}

fn b_code(args: &[Value]) -> Result<Value, String> {
    let s = as_str_v(args.first().ok_or("code() expects 1 argument")?).map_err(|e| format!("code(): {}", e))?;
    match s.chars().next() {
        Some(c) => Ok(Value::Num(c as u32 as f64)),
        None => Err("code(): the string is empty".into()),
    }
}
