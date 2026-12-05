// modules/json.rs — JSON module: parse, stringify, save, load
use crate::modules::{arg_str, arity};
use crate::value::Value;

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("parse", Rc_fn(|a| {
            arity(a, 1, "json.parse")?;
            let s = arg_str(a, 0, "json.parse")?;
            crate::json::parse_json(&s)
        })),
        ("stringify", Rc_fn(|a| {
            arity(a, 1, "json.stringify")?;
            crate::json::stringify(&a[0], false).map(Value::str)
        })),
        ("pretty", Rc_fn(|a| {
            arity(a, 1, "json.pretty")?;
            crate::json::stringify(&a[0], true).map(Value::str)
        })),
        ("save", Rc_fn(|a| {
            arity(a, 2, "json.save")?;
            let text = crate::json::stringify(&a[0], true)?;
            let path = arg_str(a, 1, "json.save")?;
            std::fs::write(&path, text).map_err(|e| format!("json.save(): cannot write '{}': {}", path, e))?;
            Ok(Value::Nothing)
        })),
        ("load", Rc_fn(|a| {
            arity(a, 1, "json.load")?;
            let path = arg_str(a, 0, "json.load")?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("json.load(): cannot read '{}': {}", path, e))?;
            crate::json::parse_json(&text)
        })),
    ];
    ("json".to_string(), crate::modules::module_def("json", f))
}

#[allow(non_snake_case)]
fn Rc_fn(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> crate::value::NativeFn {
    std::rc::Rc::new(f)
}
