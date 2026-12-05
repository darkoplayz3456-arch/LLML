// modules/random.rs — deterministic pseudo-random utilities
use crate::modules::{arg_num, arity};
use crate::rng::{shuffle_slice, Rng};
use crate::value::Value;

pub fn module() -> (String, Value) {
    let rng = Rng::shared();

    let mut f: Vec<(&str, crate::value::NativeFn)> = vec![];

    let seed_rng = rng.clone();
    f.push(("seed", std::rc::Rc::new(move |a: &[Value]| {
        arity(a, 1, "random.seed")?;
        let x = arg_num(a, 0, "random.seed")?;
        if x < 0.0 {
            return Err("random.seed(): the seed must be >= 0".into());
        }
        *seed_rng.borrow_mut() = Rng::new(x as u64);
        Ok(Value::Nothing)
    })));

    let number_rng = rng.clone();
    f.push(("number", std::rc::Rc::new(move |a: &[Value]| {
        arity(a, 2, "random.number")?;
        let lo = arg_num(a, 0, "random.number")?;
        let hi = arg_num(a, 1, "random.number")?;
        let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        Ok(Value::Num(number_rng.borrow_mut().range_f64(lo, hi)))
    })));

    let int_rng = rng.clone();
    f.push(("integer", std::rc::Rc::new(move |a: &[Value]| {
        arity(a, 2, "random.integer")?;
        let lo = arg_num(a, 0, "random.integer")?;
        let hi = arg_num(a, 1, "random.integer")?;
        if lo.fract() != 0.0 || hi.fract() != 0.0 {
            return Err("random.integer(): both bounds must be whole numbers".into());
        }
        let (lo, hi) = (lo as i64, hi as i64);
        if hi - lo > 1_000_000_000 {
            return Err("random.integer(): range too large (limit 1,000,000,000)".into());
        }
        let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        Ok(Value::Num(int_rng.borrow_mut().range_i64(lo, hi) as f64))
    })));

    let prob_rng = rng.clone();
    f.push(("probability", std::rc::Rc::new(move |_a: &[Value]| {
        Ok(Value::Num(prob_rng.borrow_mut().next_f64()))
    })));

    let gauss_rng = rng.clone();
    f.push(("gaussian", std::rc::Rc::new(move |a: &[Value]| {
        if a.len() > 2 {
            return Err("random.gaussian() expects at most 2 arguments — gaussian(mean?, sd?)".into());
        }
        let mean = if a.len() >= 1 { arg_num(a, 0, "random.gaussian")? } else { 0.0 };
        let sd = if a.len() == 2 { arg_num(a, 1, "random.gaussian")? } else { 1.0 };
        if sd < 0.0 {
            return Err("random.gaussian(): the standard deviation must be >= 0".into());
        }
        Ok(Value::Num(gauss_rng.borrow_mut().gaussian(mean, sd)))
    })));

    let choice_rng = rng.clone();
    f.push(("choice", std::rc::Rc::new(move |a: &[Value]| {
        arity(a, 1, "random.choice")?;
        let l = crate::value::as_list_v(&a[0]).map_err(|e| format!("random.choice(): {}", e))?;
        let l = l.borrow();
        if l.is_empty() {
            return Err("random.choice(): cannot choose from an empty list".into());
        }
        let idx = (choice_rng.borrow_mut().next_f64() * l.len() as f64).floor() as usize;
        Ok(l[idx.min(l.len() - 1)].clone())
    })));

    let shuffle_rng = rng.clone();
    f.push(("shuffle", std::rc::Rc::new(move |a: &[Value]| {
        arity(a, 1, "random.shuffle")?;
        let l = crate::value::as_list_v(&a[0]).map_err(|e| format!("random.shuffle(): {}", e))?;
        let mut items = l.borrow().clone();
        shuffle_slice(&mut items, &mut shuffle_rng.borrow_mut());
        Ok(Value::list(items))
    })));

    let sample_rng = rng.clone();
    f.push(("sample", std::rc::Rc::new(move |a: &[Value]| {
        arity(a, 2, "random.sample")?;
        let l = crate::value::as_list_v(&a[0]).map_err(|e| format!("random.sample(): {}", e))?;
        let k = arg_num(a, 1, "random.sample")?;
        if k.fract() != 0.0 || k < 0.0 {
            return Err("random.sample(): k must be a whole number >= 0".into());
        }
        let mut items = l.borrow().clone();
        let k = k as usize;
        if k > items.len() {
            return Err(format!("random.sample(): cannot sample {} items from a list of {}", k, items.len()));
        }
        // partial Fisher–Yates: shuffle the first k picks only
        for i in 0..k.min(items.len().saturating_sub(1)) {
            let j = i + (sample_rng.borrow_mut().next_f64() * (items.len() - i) as f64).floor() as usize;
            let j = j.min(items.len() - 1);
            items.swap(i, j);
        }
        items.truncate(k);
        Ok(Value::list(items))
    })));

    ("random".to_string(), crate::modules::module_def("random", f))
}
