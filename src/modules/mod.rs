// modules/mod.rs — LLML standard library modules
pub mod math;
pub mod strings;
pub mod random;
pub mod json;
pub mod tensor;
pub mod tokens;
pub mod model;
pub mod data;
pub mod time;

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{NativeFn, Value};

pub fn all_modules() -> Vec<(String, Value)> {
    vec![
        math::module(),
        strings::module(),
        random::module(),
        json::module(),
        tensor::module(),
        tokens::module(),
        model::module(),
        data::module(),
        time::module(),
    ]
}

/// Wrap a closure into a native function value.
#[allow(non_snake_case)]
pub fn Rc_fn(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> NativeFn {
    Rc::new(f)
}

/// Build a module value from (name, function) pairs.
pub fn module_def(name: &str, fns: Vec<(&str, NativeFn)>) -> Value {
    Value::Module(Rc::new(crate::value::ModuleDef {
        name: name.to_string(),
        fns: fns.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        consts: HashMap::new(),
    }))
}

// ----- argument helpers shared by all modules -----

pub fn arity(args: &[Value], n: usize, fname: &str) -> Result<(), String> {
    if args.len() != n {
        Err(format!("{}() expects {} argument(s), got {}", fname, n, args.len()))
    } else {
        Ok(())
    }
}

pub fn arg_num(args: &[Value], i: usize, fname: &str) -> Result<f64, String> {
    let v = args.get(i).ok_or_else(|| format!("{}() is missing argument {}", fname, i + 1))?;
    crate::value::as_num(v).map_err(|e| format!("{}(): {}", fname, e))
}

pub fn arg_str(args: &[Value], i: usize, fname: &str) -> Result<String, String> {
    let v = args.get(i).ok_or_else(|| format!("{}() is missing argument {}", fname, i + 1))?;
    crate::value::as_str_v(v).map_err(|e| format!("{}(): {}", fname, e))
}

pub fn arg_list(args: &[Value], i: usize, fname: &str) -> Result<crate::value::ListRef, String> {
    let v = args.get(i).ok_or_else(|| format!("{}() is missing argument {}", fname, i + 1))?;
    crate::value::as_list_v(v).map_err(|e| format!("{}(): {}", fname, e))
}

pub fn arg_map(args: &[Value], i: usize, fname: &str) -> Result<crate::value::MapRef, String> {
    let v = args.get(i).ok_or_else(|| format!("{}() is missing argument {}", fname, i + 1))?;
    crate::value::as_map_v(v).map_err(|e| format!("{}(): {}", fname, e))
}

pub fn arg_tensor(args: &[Value], i: usize, fname: &str) -> Result<Rc<crate::value::Tensor>, String> {
    let v = args.get(i).ok_or_else(|| format!("{}() is missing argument {}", fname, i + 1))?;
    crate::value::as_tensor_v(v).map_err(|e| format!("{}(): {}", fname, e))
}

pub fn arg_model(args: &[Value], i: usize, fname: &str) -> Result<crate::value::Model, String> {
    let v = args.get(i).ok_or_else(|| format!("{}() is missing argument {}", fname, i + 1))?;
    crate::value::as_model_v(v).map_err(|e| format!("{}(): {}", fname, e))
}

/// Accept either a single list/tensor of numbers or several number arguments.
pub fn collect_nums(args: &[Value], fname: &str) -> Result<Vec<f64>, String> {
    if args.len() == 1 {
        match &args[0] {
            Value::List(l) => {
                let l = l.borrow();
                let mut out = vec![];
                for v in l.iter() {
                    out.push(crate::value::as_num(v).map_err(|e| format!("{}(): {}", fname, e))?);
                }
                return Ok(out);
            }
            Value::Tensor(t) => return Ok(t.data.clone()),
            _ => {}
        }
    }
    let mut out = vec![];
    for v in args {
        out.push(crate::value::as_num(v).map_err(|e| format!("{}(): {}", fname, e))?);
    }
    Ok(out)
}

/// Turn a list of numbers into a shape vector for tensor constructors.
pub fn arg_shape(args: &[Value], i: usize, fname: &str) -> Result<Vec<usize>, String> {
    let l = arg_list(args, i, fname)?;
    let l = l.borrow();
    if l.is_empty() {
        return Err(format!("{}(): shape cannot be empty", fname));
    }
    let mut shape = vec![];
    for v in l.iter() {
        let x = crate::value::as_num(v).map_err(|e| format!("{}(): {}", fname, e))?;
        if x.fract() != 0.0 || x < 0.0 {
            return Err(format!("{}(): shape dimensions must be whole numbers >= 0, got {}", fname, crate::value::num_display(x)));
        }
        shape.push(x as usize);
    }
    if shape.iter().any(|&d| d == 0) {
        return Err(format!("{}(): shape dimensions must be at least 1", fname));
    }
    Ok(shape)
}
