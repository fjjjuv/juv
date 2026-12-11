//! `jstr(v)` — JSON.stringify for the JS bridge (`juv ingest f.js`):
//! value → compact JSON (`{"k":1}`, `true`, `null`, no space).

use crate::RtValue;

/// `jstr(v)` — value → compact JSON (JS: `{"k":1}`, `true`, `null`).
pub fn jstr(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Str(dump(v))),
        _ => Err(crate::terr!("jstr expects 1 arg", "jstr attend 1 arg")),
    }
}

fn dump(v: &RtValue) -> String {
    match v {
        RtValue::Int(i) => i.to_string(),
        RtValue::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() && f.abs() < 9e15 {
                format!("{}", *f as i64)
            } else {
                format!("{f}")
            }
        }
        RtValue::Str(s) => format!("\"{s}\""),
        RtValue::Bool(b) => b.to_string(),
        RtValue::None => "null".into(),
        RtValue::List(l) => {
            let items = l.lock().unwrap();
            format!("[{}]", items.iter().map(dump).collect::<Vec<_>>().join(","))
        }
        RtValue::Dict(d) => {
            let m = d.lock().unwrap();
            format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("{}:{}", dump(&k.to_value()), dump(v)))
                .collect::<Vec<_>>().join(","))
        }
        _ => "null".into(),
    }
}
