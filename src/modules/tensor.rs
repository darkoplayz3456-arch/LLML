// modules/tensor.rs — N-D tensors for embeddings, gradients and linear algebra
use std::rc::Rc;

use crate::modules::{arg_num, arg_shape, arg_tensor, arity, collect_nums, Rc_fn};
use crate::value::{Tensor, Value};

fn same_shape(a: &Tensor, b: &Tensor, fname: &str) -> Result<(), String> {
    if a.shape != b.shape {
        return Err(format!("{}(): tensor shapes differ ([{}] vs [{}])", fname, a.shape_str(), b.shape_str()));
    }
    Ok(())
}

fn make(shape: Vec<usize>, fill: f64) -> Value {
    Value::Tensor(Rc::new(Tensor::new(shape, fill)))
}

fn elementwise(a: &Tensor, b: &Tensor, f: impl Fn(f64, f64) -> f64) -> Tensor {
    Tensor { shape: a.shape.clone(), data: a.data.iter().zip(b.data.iter()).map(|(x, y)| f(*x, *y)).collect() }
}

fn map_t(t: &Tensor, f: impl Fn(f64) -> f64) -> Tensor {
    Tensor { shape: t.shape.clone(), data: t.data.iter().map(|x| f(*x)).collect() }
}

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("zeros", Rc_fn(|a| {
            arity(a, 1, "tensor.zeros")?;
            Ok(make(arg_shape(a, 0, "tensor.zeros")?, 0.0))
        })),
        ("ones", Rc_fn(|a| {
            arity(a, 1, "tensor.ones")?;
            Ok(make(arg_shape(a, 0, "tensor.ones")?, 1.0))
        })),
        ("full", Rc_fn(|a| {
            arity(a, 2, "tensor.full")?;
            let v = arg_num(a, 1, "tensor.full")?;
            Ok(make(arg_shape(a, 0, "tensor.full")?, v))
        })),
        ("random", Rc_fn(|a| {
            arity(a, 1, "tensor.random")?;
            let shape = arg_shape(a, 0, "tensor.random")?;
            let mut rng = crate::rng::Rng::from_time();
            let n = Tensor::numel_of(&shape);
            Ok(Value::Tensor(Rc::new(Tensor { shape, data: (0..n).map(|_| rng.next_f64()).collect() })))
        })),
        ("from", Rc_fn(|a| {
            arity(a, 1, "tensor.from")?;
            Ok(Value::Tensor(Rc::new(Tensor::from_nested(&a[0]).map_err(|e| format!("tensor.from(): {}", e))?)))
        })),
        ("tolist", Rc_fn(|a| {
            arity(a, 1, "tensor.tolist")?;
            Ok(arg_tensor(a, 0, "tensor.tolist")?.to_value())
        })),
        ("shape", Rc_fn(|a| {
            arity(a, 1, "tensor.shape")?;
            let t = arg_tensor(a, 0, "tensor.shape")?;
            Ok(Value::list(t.shape.iter().map(|d| Value::Num(*d as f64)).collect()))
        })),
        ("size", Rc_fn(|a| {
            arity(a, 1, "tensor.size")?;
            Ok(Value::Num(arg_tensor(a, 0, "tensor.size")?.data.len() as f64))
        })),
        ("add", Rc_fn(|a| {
            arity(a, 2, "tensor.add")?;
            let t1 = arg_tensor(a, 0, "tensor.add")?;
            let t2 = arg_tensor(a, 1, "tensor.add")?;
            same_shape(&t1, &t2, "tensor.add")?;
            Ok(Value::Tensor(Rc::new(elementwise(&t1, &t2, |x, y| x + y))))
        })),
        ("sub", Rc_fn(|a| {
            arity(a, 2, "tensor.sub")?;
            let t1 = arg_tensor(a, 0, "tensor.sub")?;
            let t2 = arg_tensor(a, 1, "tensor.sub")?;
            same_shape(&t1, &t2, "tensor.sub")?;
            Ok(Value::Tensor(Rc::new(elementwise(&t1, &t2, |x, y| x - y))))
        })),
        ("mul", Rc_fn(|a| {
            arity(a, 2, "tensor.mul")?;
            let t1 = arg_tensor(a, 0, "tensor.mul")?;
            let t2 = arg_tensor(a, 1, "tensor.mul")?;
            same_shape(&t1, &t2, "tensor.mul")?;
            Ok(Value::Tensor(Rc::new(elementwise(&t1, &t2, |x, y| x * y))))
        })),
        ("scale", Rc_fn(|a| {
            arity(a, 2, "tensor.scale")?;
            let t = arg_tensor(a, 0, "tensor.scale")?;
            let k = arg_num(a, 1, "tensor.scale")?;
            Ok(Value::Tensor(Rc::new(map_t(&t, |x| x * k))))
        })),
        ("matmul", Rc_fn(|a| {
            arity(a, 2, "tensor.matmul")?;
            let t1 = arg_tensor(a, 0, "tensor.matmul")?;
            let t2 = arg_tensor(a, 1, "tensor.matmul")?;
            if t1.shape.len() != 2 || t2.shape.len() != 2 {
                return Err(format!(
                    "tensor.matmul(): needs two 2-D tensors shaped (m,k) and (k,n) — got [{}] and [{}]",
                    t1.shape_str(), t2.shape_str()
                ));
            }
            let (m, k1) = (t1.shape[0], t1.shape[1]);
            let (k2, n) = (t2.shape[0], t2.shape[1]);
            if k1 != k2 {
                return Err(format!(
                    "tensor.matmul(): inner dimensions must match — [{}] x [{}] is invalid",
                    t1.shape_str(), t2.shape_str()
                ));
            }
            let mut out = vec![0.0; m * n];
            for i in 0..m {
                for j in 0..n {
                    let mut acc = 0.0;
                    for kk in 0..k1 {
                        acc += t1.data[i * k1 + kk] * t2.data[kk * n + j];
                    }
                    out[i * n + j] = acc;
                }
            }
            Ok(Value::Tensor(Rc::new(Tensor { shape: vec![m, n], data: out })))
        })),
        ("transpose", Rc_fn(|a| {
            arity(a, 1, "tensor.transpose")?;
            let t = arg_tensor(a, 0, "tensor.transpose")?;
            if t.shape.len() != 2 {
                return Err(format!("tensor.transpose(): needs a 2-D tensor — got shape [{}]", t.shape_str()));
            }
            let (m, n) = (t.shape[0], t.shape[1]);
            let mut out = vec![0.0; m * n];
            for i in 0..m {
                for j in 0..n {
                    out[j * m + i] = t.data[i * n + j];
                }
            }
            Ok(Value::Tensor(Rc::new(Tensor { shape: vec![n, m], data: out })))
        })),
        ("sum", Rc_fn(|a| {
            arity(a, 1, "tensor.sum")?;
            Ok(Value::Num(arg_tensor(a, 0, "tensor.sum")?.data.iter().sum()))
        })),
        ("mean", Rc_fn(|a| {
            arity(a, 1, "tensor.mean")?;
            let t = arg_tensor(a, 0, "tensor.mean")?;
            if t.data.is_empty() {
                return Err("tensor.mean(): of an empty tensor".into());
            }
            Ok(Value::Num(t.data.iter().sum::<f64>() / t.data.len() as f64))
        })),
        ("max", Rc_fn(|a| {
            arity(a, 1, "tensor.max")?;
            let t = arg_tensor(a, 0, "tensor.max")?;
            t.data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let best = t.data.iter().cloned().reduce(f64::max).ok_or("tensor.max(): of an empty tensor")?;
            Ok(Value::Num(best))
        })),
        ("min", Rc_fn(|a| {
            arity(a, 1, "tensor.min")?;
            let t = arg_tensor(a, 0, "tensor.min")?;
            let best = t.data.iter().cloned().reduce(f64::min).ok_or("tensor.min(): of an empty tensor")?;
            Ok(Value::Num(best))
        })),
        ("argmax", Rc_fn(|a| {
            arity(a, 1, "tensor.argmax")?;
            let t = arg_tensor(a, 0, "tensor.argmax")?;
            let mut best = 0usize;
            let mut best_v = f64::NEG_INFINITY;
            for (i, x) in t.data.iter().enumerate() {
                if *x > best_v {
                    best_v = *x;
                    best = i;
                }
            }
            Ok(Value::Num(best as f64))
        })),
        ("flatten", Rc_fn(|a| {
            arity(a, 1, "tensor.flatten")?;
            Ok(Value::list(arg_tensor(a, 0, "tensor.flatten")?.data.iter().map(|x| Value::Num(*x)).collect()))
        })),
        ("reshape", Rc_fn(|a| {
            arity(a, 2, "tensor.reshape")?;
            let t = arg_tensor(a, 0, "tensor.reshape")?;
            let shape = arg_shape(a, 1, "tensor.reshape")?;
            let n = Tensor::numel_of(&shape);
            if n != t.data.len() {
                return Err(format!(
                    "tensor.reshape(): cannot reshape {} elements into shape [{}] (needs {})",
                    t.data.len(),
                    shape.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(" "),
                    n
                ));
            }
            Ok(Value::Tensor(Rc::new(Tensor { shape, data: t.data.clone() })))
        })),
        ("relu", Rc_fn(|a| {
            arity(a, 1, "tensor.relu")?;
            {
            let t = arg_tensor(a, 0, "tensor.relu")?;
            Ok(Value::Tensor(Rc::new(map_t(&t, |x| x.max(0.0)))))
        }
        })),
        ("sigmoid", Rc_fn(|a| {
            arity(a, 1, "tensor.sigmoid")?;
            {
            let t = arg_tensor(a, 0, "tensor.sigmoid")?;
            Ok(Value::Tensor(Rc::new(map_t(&t, |x| 1.0 / (1.0 + (-x).exp())))))
        }
        })),
        ("row", Rc_fn(|a| {
            arity(a, 2, "tensor.row")?;
            let t = arg_tensor(a, 0, "tensor.row")?;
            if t.shape.len() != 2 {
                return Err(format!("tensor.row(): needs a 2-D tensor — got shape [{}]", t.shape_str()));
            }
            let i = arg_num(a, 1, "tensor.row")?;
            let idx = crate::value::as_index(i, t.shape[0], "tensor.row index").map_err(|e| format!("tensor.row(): {}", e))?;
            let data = t.data[idx * t.shape[1]..(idx + 1) * t.shape[1]].to_vec();
            Ok(Value::Tensor(Rc::new(Tensor { shape: vec![t.shape[1]], data })))
        })),
        ("col", Rc_fn(|a| {
            arity(a, 2, "tensor.col")?;
            let t = arg_tensor(a, 0, "tensor.col")?;
            if t.shape.len() != 2 {
                return Err(format!("tensor.col(): needs a 2-D tensor — got shape [{}]", t.shape_str()));
            }
            let j = arg_num(a, 1, "tensor.col")?;
            let idx = crate::value::as_index(j, t.shape[1], "tensor.col index").map_err(|e| format!("tensor.col(): {}", e))?;
            let (m, n) = (t.shape[0], t.shape[1]);
            let data = (0..m).map(|i| t.data[i * n + idx]).collect();
            Ok(Value::Tensor(Rc::new(Tensor { shape: vec![m], data })))
        })),
        ("dot", Rc_fn(|a| {
            arity(a, 2, "tensor.dot")?;
            let u = collect_nums(&a[0..1], "tensor.dot")?;
            let v = collect_nums(&a[1..2], "tensor.dot")?;
            if u.len() != v.len() {
                return Err(format!("tensor.dot(): vectors must be the same length ({} vs {})", u.len(), v.len()));
            }
            Ok(Value::Num(u.iter().zip(v.iter()).map(|(x, y)| x * y).sum()))
        })),
        ("norm", Rc_fn(|a| {
            arity(a, 1, "tensor.norm")?;
            let t = arg_tensor(a, 0, "tensor.norm")?;
            Ok(Value::Num(t.data.iter().map(|x| x * x).sum::<f64>().sqrt()))
        })),
        ("describe", Rc_fn(|a| {
            arity(a, 1, "tensor.describe")?;
            let t = arg_tensor(a, 0, "tensor.describe")?;
            let m = crate::value::OrderedMap::new();
            let mut m = m;
            m.set("shape".into(), Value::list(t.shape.iter().map(|d| Value::Num(*d as f64)).collect()));
            m.set("size".into(), Value::Num(t.data.len() as f64));
            m.set("min".into(), Value::Num(t.data.iter().cloned().reduce(f64::min).unwrap_or(0.0)));
            m.set("max".into(), Value::Num(t.data.iter().cloned().reduce(f64::max).unwrap_or(0.0)));
            m.set("mean".into(), Value::Num(t.data.iter().sum::<f64>() / t.data.len().max(1) as f64));
            Ok(Value::map(m))
        })),
    ];
    ("tensor".to_string(), crate::modules::module_def("tensor", f))
}
