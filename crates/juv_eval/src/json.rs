//! Minimal zero-dep JSON for the Python bridge (M7):
//! serialization of Juv args → JSON; result parsing
//! is in `json_parse.rs` (Json → Value).
//! Scope: what `json.dumps`/`json.loads` produce.

use crate::value::Value;

/// `Value` Juv → texte JSON (`json.dumps`-compatible).
pub fn to_json(v: &Value) -> Result<String, String> {
    let mut s = String::new();
    write_json(v, &mut s)?;
    Ok(s)
}

fn write_json(v: &Value, out: &mut String) -> Result<(), String> {
    match v {
        Value::Int(i) => out.push_str(&i.to_string()),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Float(f) => {
            if !f.is_finite() {
                return Err(juv_rt::terr!("non-finite float not serializable", "float non fini non sérialisable"));
            }
            // Rust `{:?}` produces `1.5`, `1.0`… — valid JSON number.
            out.push_str(&format!("{f:?}"));
        }
        Value::None => out.push_str("null"),
        Value::Str(s) => write_str(s, out),
        Value::List(l) => {
            out.push('[');
            for (i, x) in l.lock().unwrap().iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(x, out)?;
            }
            out.push(']');
        }
        Value::Dict(d) => {
            out.push('{');
            for (i, (k, x)) in d.lock().unwrap().iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                // json.dumps stringifies non-str keys — same here.
                write_str(&format!("{k}"), out);
                out.push(':');
                write_json(x, out)?;
            }
            out.push('}');
        }
        other => {
            return Err(juv_rt::terr!("type {} not JSON-passable", "type {} non passable en JSON", other.type_name()))
        }
    }
    Ok(())
}

/// `&str` → escaped JSON literal `"…"` (request field names).
pub fn json_str(s: &str) -> String {
    let mut out = String::new();
    write_str(s, &mut out);
    out
}

pub(super) fn write_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
