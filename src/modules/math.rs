// modules/math.rs — numeric and statistical functions (AI-flavored)
use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{ModuleDef, Value};
use crate::modules::{arg_num, arity, collect_nums};

pub fn module() -> (String, Value) {
    let mut fns: HashMap<String, crate::value::NativeFn> = HashMap::new();
    let mut consts: HashMap<String, Value> = HashMap::new();

    let reg = |fns: &mut HashMap<String, crate::value::NativeFn>, name: &str, f: fn(&[Value]) -> Result<Value, String>| {
        fns.insert(name.to_string(), Rc::new(f));
    };

    consts.insert("pi".into(), Value::Num(std::f64::consts::PI));
    consts.insert("e".into(), Value::Num(std::f64::consts::E));

    reg(&mut fns, "sqrt", |a| {
        arity(a, 1, "math.sqrt")?;
        let x = arg_num(a, 0, "math.sqrt")?;
        if x < 0.0 {
            return Err(format!("math.sqrt(): cannot take the square root of {}", crate::value::num_display(x)));
        }
        Ok(Value::Num(x.sqrt()))
    });
    reg(&mut fns, "pow", |a| {
        arity(a, 2, "math.pow")?;
        Ok(Value::Num(arg_num(a, 0, "math.pow")?.powf(arg_num(a, 1, "math.pow")?)))
    });
    reg(&mut fns, "exp", |a| {
        arity(a, 1, "math.exp")?;
        Ok(Value::Num(arg_num(a, 0, "math.exp")?.exp()))
    });
    reg(&mut fns, "ln", |a| {
        arity(a, 1, "math.ln")?;
        let x = arg_num(a, 0, "math.ln")?;
        if x <= 0.0 {
            return Err("math.ln(): needs a number greater than 0".into());
        }
        Ok(Value::Num(x.ln()))
    });
    reg(&mut fns, "log2", |a| {
        arity(a, 1, "math.log2")?;
        Ok(Value::Num(arg_num(a, 0, "math.log2")?.log2()))
    });
    reg(&mut fns, "log10", |a| {
        arity(a, 1, "math.log10")?;
        Ok(Value::Num(arg_num(a, 0, "math.log10")?.log10()))
    });
    reg(&mut fns, "sin", |a| {
        arity(a, 1, "math.sin")?;
        Ok(Value::Num(arg_num(a, 0, "math.sin")?.sin()))
    });
    reg(&mut fns, "cos", |a| {
        arity(a, 1, "math.cos")?;
        Ok(Value::Num(arg_num(a, 0, "math.cos")?.cos()))
    });
    reg(&mut fns, "tan", |a| {
        arity(a, 1, "math.tan")?;
        Ok(Value::Num(arg_num(a, 0, "math.tan")?.tan()))
    });
    reg(&mut fns, "mean", |a| {
        let nums = collect_nums(a, "math.mean")?;
        if nums.is_empty() {
            return Err("math.mean(): of an empty collection".into());
        }
        Ok(Value::Num(nums.iter().sum::<f64>() / nums.len() as f64))
    });
    reg(&mut fns, "median", |a| {
        let mut nums = collect_nums(a, "math.median")?;
        if nums.is_empty() {
            return Err("math.median(): of an empty collection".into());
        }
        nums.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        let n = nums.len();
        let med = if n % 2 == 1 {
            nums[n / 2]
        } else {
            (nums[n / 2 - 1] + nums[n / 2]) / 2.0
        };
        Ok(Value::Num(med))
    });
    reg(&mut fns, "variance", |a| {
        let nums = collect_nums(a, "math.variance")?;
        if nums.len() < 2 {
            return Err("math.variance(): needs at least 2 numbers".into());
        }
        let mean = nums.iter().sum::<f64>() / nums.len() as f64;
        let v = nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / nums.len() as f64;
        Ok(Value::Num(v))
    });
    reg(&mut fns, "stdev", |a| {
        let nums = collect_nums(a, "math.stdev")?;
        if nums.len() < 2 {
            return Err("math.stdev(): needs at least 2 numbers".into());
        }
        let mean = nums.iter().sum::<f64>() / nums.len() as f64;
        let v = nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / nums.len() as f64;
        Ok(Value::Num(v.sqrt()))
    });
    reg(&mut fns, "dot", |a| {
        arity(a, 2, "math.dot")?;
        let u = collect_nums(&a[0..1], "math.dot")?;
        let v = collect_nums(&a[1..2], "math.dot")?;
        if u.len() != v.len() {
            return Err(format!("math.dot(): vectors must be the same length ({} vs {})", u.len(), v.len()));
        }
        Ok(Value::Num(u.iter().zip(v.iter()).map(|(x, y)| x * y).sum()))
    });
    reg(&mut fns, "normalize", |a| {
        let nums = collect_nums(a, "math.normalize")?;
        let norm = nums.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm == 0.0 {
            return Err("math.normalize(): cannot normalize a zero-length vector".into());
        }
        Ok(Value::list(nums.iter().map(|x| Value::Num(x / norm)).collect()))
    });
    reg(&mut fns, "clamp", |a| {
        arity(a, 3, "math.clamp")?;
        let x = arg_num(a, 0, "math.clamp")?;
        let lo = arg_num(a, 1, "math.clamp")?;
        let hi = arg_num(a, 2, "math.clamp")?;
        if lo > hi {
            return Err("math.clamp(): the lower bound must not exceed the upper bound".into());
        }
        Ok(Value::Num(x.max(lo).min(hi)))
    });
    reg(&mut fns, "sigmoid", |a| {
        arity(a, 1, "math.sigmoid")?;
        let x = arg_num(a, 0, "math.sigmoid")?;
        Ok(Value::Num(1.0 / (1.0 + (-x).exp())))
    });
    reg(&mut fns, "relu", |a| {
        arity(a, 1, "math.relu")?;
        Ok(Value::Num(arg_num(a, 0, "math.relu")?.max(0.0)))
    });
    reg(&mut fns, "softmax", |a| {
        let nums = collect_nums(a, "math.softmax")?;
        if nums.is_empty() {
            return Err("math.softmax(): of an empty collection".into());
        }
        let max = nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exps: Vec<f64> = nums.iter().map(|x| (x - max).exp()).collect();
        let total: f64 = exps.iter().sum();
        Ok(Value::list(exps.iter().map(|e| Value::Num(e / total)).collect()))
    });
    reg(&mut fns, "distance", |a| {
        arity(a, 2, "math.distance")?;
        let u = collect_nums(&a[0..1], "math.distance")?;
        let v = collect_nums(&a[1..2], "math.distance")?;
        if u.len() != v.len() {
            return Err(format!("math.distance(): vectors must be the same length ({} vs {})", u.len(), v.len()));
        }
        Ok(Value::Num(u.iter().zip(v.iter()).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt()))
    });

    (
        "math".to_string(),
        Value::Module(Rc::new(ModuleDef { name: "math".into(), fns, consts })),
    )
}
