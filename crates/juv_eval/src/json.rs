//! JSON minimal zéro-dépendance pour le pont Python (M7) :
//! sérialisation des arguments Juv → JSON ; le parsing du résultat
//! est dans `json_parse.rs` (Json → Value).
//! Périmètre : ce que `json.dumps`/`json.loads` produisent.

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
                return Err("float non fini non sérialisable".into());
            }
            // `{:?}` Rust produit `1.5`, `1.0`… — nombre JSON valide.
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
                // json.dumps stringifie les clés non-str — idem.
                write_str(&format!("{k}"), out);
                out.push(':');
                write_json(x, out)?;
            }
            out.push('}');
        }
        other => {
            return Err(format!("type {} non passable en JSON", other.type_name()))
        }
    }
    Ok(())
}

/// `&str` → littéral JSON `"…"` échappé (noms de champs de requête).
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
