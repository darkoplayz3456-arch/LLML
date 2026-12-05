// value.rs — runtime values, ordering maps, tensors, models, and shared helpers
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::Stmt;

pub type ListRef = Rc<RefCell<Vec<Value>>>;
pub type MapRef = Rc<RefCell<OrderedMap>>;
pub type NativeFn = Rc<dyn Fn(&[Value]) -> Result<Value, String>>;

// ---------- ordered map (insertion order preserved) ----------

#[derive(Clone)]
pub struct OrderedMap {
    pub entries: Vec<(String, Value)>,
    index: HashMap<String, usize>,
}

impl OrderedMap {
    pub fn new() -> Self {
        OrderedMap { entries: vec![], index: HashMap::new() }
    }
    pub fn get(&self, k: &str) -> Option<&Value> {
        self.index.get(k).map(|&i| &self.entries[i].1)
    }
    pub fn set(&mut self, k: String, v: Value) {
        if let Some(&i) = self.index.get(&k) {
            self.entries[i].1 = v;
        } else {
            self.index.insert(k.clone(), self.entries.len());
            self.entries.push((k, v));
        }
    }
    pub fn remove(&mut self, k: &str) -> Option<Value> {
        let i = *self.index.get(k)?;
        self.index.remove(k);
        let (_, v) = self.entries.remove(i);
        for (pos, (key, _)) in self.entries.iter().enumerate().skip(i) {
            self.index.insert(key.clone(), pos);
        }
        Some(v)
    }
    pub fn keys(&self) -> Vec<String> {
        self.entries.iter().map(|(k, _)| k.clone()).collect()
    }
}

// ---------- tensor ----------

#[derive(Clone)]
pub struct Tensor {
    pub shape: Vec<usize>,
    pub data: Vec<f64>,
}

impl Tensor {
    pub fn numel_of(shape: &[usize]) -> usize {
        shape.iter().product()
    }
    pub fn new(shape: Vec<usize>, fill: f64) -> Self {
        let n = Self::numel_of(&shape);
        Tensor { shape, data: vec![fill; n] }
    }
    pub fn from_nested(v: &Value) -> Result<Tensor, String> {
        fn walk(v: &Value, depth: usize, shape: &mut Vec<usize>, data: &mut Vec<f64>) -> Result<(), String> {
            match v {
                Value::Num(x) => {
                    if shape.len() != depth {
                        return Err("ragged nested lists — every row must have the same length".into());
                    }
                    data.push(*x);
                    Ok(())
                }
                Value::List(l) => {
                    let l = l.borrow();
                    if shape.len() == depth {
                        shape.push(l.len());
                    } else if shape[depth] != l.len() {
                        return Err("ragged nested lists — every row must have the same length".into());
                    }
                    for item in l.iter() {
                        walk(item, depth + 1, shape, data)?;
                    }
                    Ok(())
                }
                other => Err(format!("tensor.from() needs nested lists of numbers, found a {}", type_name(other))),
            }
        }
        let mut shape = vec![];
        let mut data = vec![];
        walk(v, 0, &mut shape, &mut data)?;
        if shape.is_empty() {
            return Err("tensor.from() needs a list — a plain number is not a tensor".into());
        }
        if Tensor::numel_of(&shape) != data.len() {
            return Err("ragged nested lists — every row must have the same length".into());
        }
        Ok(Tensor { shape, data })
    }
    pub fn to_value(&self) -> Value {
        fn build(shape: &[usize], data: &[f64], off: usize) -> (Value, usize) {
            if shape.len() == 1 {
                let items: Vec<Value> = data[off..off + shape[0]].iter().map(|&x| Value::Num(x)).collect();
                return (Value::list(items), shape[0]);
            }
            let mut items = vec![];
            let mut o = off;
            for _ in 0..shape[0] {
                let (v, used) = build(&shape[1..], data, o);
                items.push(v);
                o += used;
            }
            (Value::list(items), o - off)
        }
        if self.shape.is_empty() {
            return Value::Num(self.data.first().copied().unwrap_or(0.0));
        }
        let (v, _) = build(&self.shape, &self.data, 0);
        v
    }
    pub fn shape_str(&self) -> String {
        let dims: Vec<String> = self.shape.iter().map(|d| d.to_string()).collect();
        dims.join(" ")
    }
}

// ---------- model ----------

#[derive(Clone)]
pub enum ModelData {
    TinyLm {
        vocab: HashMap<String, usize>,
        /// word id -> [(next word id, count)]
        next: HashMap<usize, Vec<(usize, usize)>>,
        unigram: HashMap<usize, usize>,
        total: usize,
        loss: f64,
    },
    Linear {
        slope: f64,
        intercept: f64,
        mse: f64,
        r2: f64,
        trained: bool,
    },
}

#[derive(Clone)]
pub struct Model {
    pub kind: String,
    pub name: String,
    pub data: Rc<RefCell<ModelData>>,
}

// ---------- functions & modules ----------

pub struct UserFn {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

pub struct ModuleDef {
    pub name: String,
    pub fns: HashMap<String, NativeFn>,
    pub consts: HashMap<String, Value>,
}

// ---------- value ----------

#[derive(Clone)]
pub enum Value {
    Num(f64),
    Str(Rc<String>),
    Bool(bool),
    Nothing,
    List(ListRef),
    Map(MapRef),
    Func(Rc<UserFn>),
    Native(NativeFn, Rc<String>),
    Module(Rc<ModuleDef>),
    Tensor(Rc<Tensor>),
    Model(Model),
}

impl Value {
    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(items)))
    }
    pub fn map(m: OrderedMap) -> Value {
        Value::Map(Rc::new(RefCell::new(m)))
    }
    pub fn str(s: impl Into<String>) -> Value {
        Value::Str(Rc::new(s.into()))
    }
    pub fn native(name: &str, f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> Value {
        Value::Native(Rc::new(f), Rc::new(name.to_string()))
    }
}

// ---------- display / type / truthiness / equality ----------

pub fn num_display(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if x.fract() == 0.0 && x.abs() < 1e16 {
        return format!("{}", x as i64);
    }
    format!("{}", x)
}

pub fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Num(_) => "number",
        Value::Str(_) => "string",
        Value::Bool(_) => "boolean",
        Value::Nothing => "nothing",
        Value::List(_) => "list",
        Value::Map(_) => "map",
        Value::Func(_) | Value::Native(..) => "function",
        Value::Module(_) => "module",
        Value::Tensor(_) => "tensor",
        Value::Model(_) => "model",
    }
}

pub fn display(v: &Value) -> String {
    match v {
        Value::Num(x) => num_display(*x),
        Value::Str(s) => (**s).clone(),
        Value::Bool(b) => if *b { "true".into() } else { "false".into() },
        Value::Nothing => "nothing".into(),
        Value::List(l) => {
            let l = l.borrow();
            let parts: Vec<String> = l.iter().map(repr).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Map(m) => {
            let m = m.borrow();
            let parts: Vec<String> = m.entries.iter().map(|(k, v)| format!("{}: {}", k, display(v))).collect();
            format!("{{{}}}", parts.join(", "))
        }
        Value::Func(f) => format!("<function {}>", f.name),
        Value::Native(_, name) => format!("<function {}>", name),
        Value::Module(m) => format!("<module {}>", m.name),
        Value::Tensor(t) => {
            if Tensor::numel_of(&t.shape) <= 8 {
                display(&t.to_value())
            } else {
                format!("<tensor shape [{}]>", t.shape_str())
            }
        }
        Value::Model(m) => format!("<model '{}' ({})>", m.name, m.kind),
    }
}

pub fn repr(v: &Value) -> String {
    match v {
        Value::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\t', "\\t")),
        other => display(other),
    }
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Nothing => false,
        Value::Num(x) => *x != 0.0,
        Value::Str(s) => !s.is_empty(),
        Value::List(l) => !l.borrow().is_empty(),
        Value::Map(m) => !m.borrow().entries.is_empty(),
        _ => true,
    }
}

pub fn equals(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Nothing, Value::Nothing) => true,
        (Value::List(x), Value::List(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let x = x.borrow();
            let y = y.borrow();
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| equals(a, b))
        }
        (Value::Map(x), Value::Map(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let x = x.borrow();
            let y = y.borrow();
            x.entries.len() == y.entries.len()
                && x.entries.iter().zip(y.entries.iter()).all(|((ka, va), (kb, vb))| ka == kb && equals(va, vb))
        }
        (Value::Tensor(x), Value::Tensor(y)) => {
            Rc::ptr_eq(x, y) || (x.shape == y.shape && x.data.iter().zip(y.data.iter()).all(|(a, b)| a == b))
        }
        _ => false,
    }
}

pub fn compare(op: &str, a: &Value, b: &Value) -> Result<bool, String> {
    use std::cmp::Ordering::*;
    let o = match (a, b) {
        (Value::Num(x), Value::Num(y)) => {
            x.partial_cmp(y).ok_or_else(|| "cannot compare NaN".to_string())?
        }
        (Value::Str(x), Value::Str(y)) => x.cmp(y),
        _ => {
            return Err(format!(
                "cannot compare {} and {} — comparisons work on number with number and string with string",
                type_name(a),
                type_name(b)
            ))
        }
    };
    Ok(match op {
        "<" => o == Less,
        ">" => o == Greater,
        "<=" => o != Greater,
        ">=" => o != Less,
        _ => unreachable!(),
    })
}

// ---------- conversions ----------

pub fn as_num(v: &Value) -> Result<f64, String> {
    match v {
        Value::Num(x) => Ok(*x),
        other => Err(format!("expected a number, got a {}", type_name(other))),
    }
}

pub fn as_str_v(v: &Value) -> Result<String, String> {
    match v {
        Value::Str(s) => Ok((**s).clone()),
        other => Err(format!("expected a string, got a {}", type_name(other))),
    }
}

pub fn as_list_v(v: &Value) -> Result<ListRef, String> {
    match v {
        Value::List(l) => Ok(l.clone()),
        other => Err(format!("expected a list, got a {}", type_name(other))),
    }
}

pub fn as_map_v(v: &Value) -> Result<MapRef, String> {
    match v {
        Value::Map(m) => Ok(m.clone()),
        other => Err(format!("expected a map, got a {}", type_name(other))),
    }
}

pub fn as_tensor_v(v: &Value) -> Result<Rc<Tensor>, String> {
    match v {
        Value::Tensor(t) => Ok(t.clone()),
        other => Err(format!("expected a tensor, got a {}", type_name(other))),
    }
}

pub fn as_model_v(v: &Value) -> Result<Model, String> {
    match v {
        Value::Model(m) => Ok(m.clone()),
        other => Err(format!("expected a model, got a {}", type_name(other))),
    }
}

/// Numeric index for lists/strings: supports negative indices, returns 0..len-1.
pub fn as_index(x: f64, len: usize, what: &str) -> Result<usize, String> {
    if x.fract() != 0.0 {
        return Err(format!("{} must be a whole number, got {}", what, num_display(x)));
    }
    let mut idx = x as i64;
    if idx < 0 {
        idx += len as i64;
    }
    if idx < 0 || idx >= len as i64 {
        return Err(format!("{} {} is out of range (length {})", what, num_display(x), len));
    }
    Ok(idx as usize)
}

/// Insert position: 0..=len allowed (end = append).
pub fn as_insert_pos(x: f64, len: usize) -> Result<usize, String> {
    if x.fract() != 0.0 {
        return Err(format!("insert position must be a whole number, got {}", num_display(x)));
    }
    let mut idx = x as i64;
    if idx < 0 {
        idx += len as i64 + 1;
    }
    if idx < 0 || idx > len as i64 {
        return Err(format!("insert position {} is out of range (length {})", num_display(x), len));
    }
    Ok(idx as usize)
}

/// Normalize a (start, end) slice range with negative-index support; end is exclusive.
pub fn norm_range(start: f64, end: Option<f64>, len: usize, what: &str) -> Result<(usize, usize), String> {
    let end = end.unwrap_or(len as f64);
    if end.fract() != 0.0 {
        return Err(format!("{}: end must be a whole number", what));
    }
    let s = as_index(start, len, "slice start").map_err(|e| format!("{}: {}", what, e))?;
    let mut e2 = end;
    if e2 < 0.0 {
        e2 += len as f64;
    }
    if e2 < 0.0 {
        e2 = 0.0;
    }
    let e_int = ((e2 as usize)).min(len);
    if s > e_int {
        return Err(format!("{}: start {} is after end {}", what, s, e_int));
    }
    Ok((s, e_int))
}
