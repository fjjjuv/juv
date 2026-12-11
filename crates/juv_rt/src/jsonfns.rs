//! `jparse` — JSON.parse for the JS bridge (`juv ingest f.js`):
//! JSON text → Juv value. Cursor in `jsonlex.rs`
//! (zéro-dépendance).

use crate::jsonlex::J;
use crate::{RtKey, RtValue};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// `jparse(s)` — JSON text → Juv value (obj→dict, arr→list,
/// num→int if integral else float, null→none).
pub fn jparse(args: &[RtValue]) -> Result<RtValue, String> {
    let [RtValue::Str(s)] = args else {
        return Err(crate::terr!("jparse expects 1 str", "jparse attend 1 str"));
    };
    let mut p = J { b: s.as_bytes(), i: 0 };
    let v = val(&mut p)?;
    p.ws();
    if p.i != p.b.len() {
        return Err(crate::terr!("JSON.parse: trailing characters", "JSON.parse : caractères en trop"));
    }
    Ok(v)
}

/// JSON value: object, array, string, literal or number.
fn val(p: &mut J) -> Result<RtValue, String> {
    p.ws();
    match *p.b.get(p.i).ok_or(crate::terr!("JSON.parse: premature end", "JSON.parse : fin prématurée"))? {
        b'{' => {
            p.i += 1;
            let mut m = BTreeMap::new();
            p.ws();
            if p.b.get(p.i) == Some(&b'}') {
                p.i += 1;
                return Ok(RtValue::Dict(Arc::new(Mutex::new(m))));
            }
            loop {
                let k = p.string()?;
                p.at(b':')?;
                m.insert(RtKey::Str(k), val(p)?);
                p.ws();
                if p.b.get(p.i) == Some(&b'}') {
                    p.i += 1;
                    return Ok(RtValue::Dict(Arc::new(Mutex::new(m))));
                }
                p.at(b',')?;
            }
        }
        b'[' => {
            p.i += 1;
            let mut v = vec![];
            p.ws();
            if p.b.get(p.i) == Some(&b']') {
                p.i += 1;
                return Ok(RtValue::List(Arc::new(Mutex::new(v))));
            }
            loop {
                v.push(val(p)?);
                p.ws();
                if p.b.get(p.i) == Some(&b']') {
                    p.i += 1;
                    return Ok(RtValue::List(Arc::new(Mutex::new(v))));
                }
                p.at(b',')?;
            }
        }
        b'"' => Ok(RtValue::Str(p.string()?)),
        b't' => p.lit("true", RtValue::Bool(true)),
        b'f' => p.lit("false", RtValue::Bool(false)),
        b'n' => p.lit("null", RtValue::None),
        _ => p.num(),
    }
}
