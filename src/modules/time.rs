// modules/time.rs — clocks, dates and sleeps
use std::time::{SystemTime, UNIX_EPOCH};

use crate::modules::{arg_num, arity};
use crate::value::Value;

const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/// Howard Hinnant's civil_from_days: days since 1970-01-01 -> (y, m, d)
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (y + if m <= 2 { 1 } else { 0 }, m, d)
}

fn clock_parts(secs: i64) -> (i64, u32, u32, u32, u32, u32, usize) {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    let weekday = ((days % 7 + 11) % 7) as usize; // 1970-01-01 was a Thursday -> index 4 with 0=Sunday
    (y, m, d, (rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32, weekday)
}

fn unix_now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn module() -> (String, Value) {
    let f: Vec<(&str, crate::value::NativeFn)> = vec![
        ("now", Rc_fn(|_a| {
            let secs = unix_now().floor() as i64;
            let (y, m, d, hh, mm, ss, wd) = clock_parts(secs);
            let mut out = crate::value::OrderedMap::new();
            out.set("year".into(), Value::Num(y as f64));
            out.set("month".into(), Value::Num(m as f64));
            out.set("day".into(), Value::Num(d as f64));
            out.set("hour".into(), Value::Num(hh as f64));
            out.set("minute".into(), Value::Num(mm as f64));
            out.set("second".into(), Value::Num(ss as f64));
            out.set("weekday".into(), Value::str(WEEKDAYS[wd]));
            out.set("unix".into(), Value::Num(unix_now()));
            Ok(Value::map(out))
        })),
        ("unix", Rc_fn(|_a| {
            Ok(Value::Num(unix_now()))
        })),
        ("clock_ms", Rc_fn(|_a| {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as f64)
                .unwrap_or(0.0);
            Ok(Value::Num(ms))
        })),
        ("iso", Rc_fn(|a| {
            if a.len() > 1 {
                return Err("time.iso() expects at most 1 argument — time.iso(unix_seconds?)".into());
            }
            let secs = if a.len() == 1 {
                arg_num(a, 0, "time.iso")?.floor() as i64
            } else {
                unix_now().floor() as i64
            };
            let (y, m, d, hh, mm, ss, _) = clock_parts(secs);
            Ok(Value::str(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, hh, mm, ss)))
        })),
        ("sleep", Rc_fn(|a| {
            arity(a, 1, "time.sleep")?;
            let ms = arg_num(a, 0, "time.sleep")?;
            if ms < 0.0 || ms > 60_000.0 {
                return Err("time.sleep(): the duration must be between 0 and 60000 milliseconds".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(ms.floor() as u64));
            Ok(Value::Nothing)
        })),
    ];
    ("time".to_string(), crate::modules::module_def("time", f))
}

#[allow(non_snake_case)]
fn Rc_fn(f: impl Fn(&[Value]) -> Result<Value, String> + 'static) -> crate::value::NativeFn {
    std::rc::Rc::new(f)
}
