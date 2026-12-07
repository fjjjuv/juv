//! `jstr(v)` — JSON.stringify pour le pont JS (`juv ingest f.js`) :
//! valeur → JSON compact (`{"k":1}`, `true`, `null`, pas d'espace).

use crate::RtValue;

/// `jstr(v)` — valeur → JSON compact (JS : `{"k":1}`, `true`, `null`).
pub fn jstr(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Str(dump(v))),
        _ => Err("jstr attend 1 arg".into()),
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
