//! Marshalling `foreign` des structs déclarés (B8 suite).
//!
//! Dict Juv → buffer `i64*` des champs dans l'ordre du layout ;
//! `-> NomDeStruct` → pointeur `i64*` décodé en Dict. La mémoire
//! des pointeurs retournés appartient au callee (pas de free ici).

use crate::error::EvalError;
use crate::value::Value;
use juv_cgen::Ty;
use juv_rt::RtKey;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::sync::{Arc, Mutex};

/// Dict → buffer `i64*` des champs dans l'ordre du layout déclaré.
/// `cstrs` garde les `CString` vivants pendant l'appel.
/// Erreurs FR : clés non-str, aucun layout correspondant, champ
/// d'un type non passable.
pub fn marshal_struct(
    name: &str,
    d: &Arc<Mutex<BTreeMap<RtKey, Value>>>,
    cstrs: &mut Vec<CString>,
    line: u32,
) -> Result<Vec<i64>, EvalError> {
    let it = d.lock().unwrap();
    let keys: std::collections::BTreeSet<&str> = it
        .keys()
        .filter_map(|k| match k {
            RtKey::Str(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();
    if keys.len() != it.len() {
        return Err(EvalError::new(
            format!("{name} : dict non passable en FFI (clés str requises)"),
            line,
        ));
    }
    let Some((sn, fs)) = juv_cgen::struct_for_keys(&keys) else {
        return Err(EvalError::new(
            format!("{name} : aucun struct déclaré pour les champs {keys:?}"),
            line,
        ));
    };
    let mut b = Vec::with_capacity(fs.len());
    for (f, t) in &fs {
        let v = &it[&RtKey::Str(f.clone())];
        let slot = match (v, t) {
            (Value::Int(i), Ty::Int) => *i,
            (Value::Bool(x), Ty::Int) | (Value::Bool(x), Ty::Bool) => *x as i64,
            (Value::Float(x), Ty::Float) => x.to_bits() as i64,
            (Value::Int(i), Ty::Float) => (*i as f64).to_bits() as i64,
            (Value::Str(s), Ty::CStr) => match CString::new(s.as_str()) {
                Ok(c) => {
                    cstrs.push(c);
                    cstrs.last().unwrap().as_ptr() as i64
                }
                Err(_) => {
                    return Err(EvalError::new(
                        format!("{name} : champ {f}.{sn} avec NUL interne"),
                        line,
                    ))
                }
            },
            _ => {
                return Err(EvalError::new(
                    format!(
                        "{name} : champ {f}.{sn} — type {} non passable",
                        v.type_name()
                    ),
                    line,
                ))
            }
        };
        b.push(slot);
    }
    Ok(b)
}

/// `-> NomDeStruct` : pointeur `i64*` sur les slots de champs →
/// Dict Juv. Pointeur nul → `none` ; mémoire au callee.
pub fn decode_struct(
    name: &str,
    r: i64,
    line: u32,
) -> Result<Value, EvalError> {
    let Some(sn) = juv_cgen::ret_struct(name) else {
        return Err(EvalError::new(
            format!("{name} : struct de retour non déclaré"),
            line,
        ));
    };
    let Some(fs) = juv_cgen::struct_fields(&sn) else {
        return Err(EvalError::new(
            format!("{name} : struct « {sn} » non déclaré"),
            line,
        ));
    };
    if r == 0 {
        return Ok(Value::None);
    }
    let b = unsafe { std::slice::from_raw_parts(r as *const i64, fs.len()) };
    let mut m = BTreeMap::new();
    for ((f, t), slot) in fs.iter().zip(b) {
        let v = match t {
            Ty::Float => Value::Float(f64::from_bits(*slot as u64)),
            Ty::Bool => Value::Bool(*slot != 0),
            Ty::CStr => {
                let p = *slot as *const i8;
                if p.is_null() {
                    Value::None
                } else {
                    Value::Str(
                        unsafe { CStr::from_ptr(p) }
                            .to_string_lossy()
                            .into_owned(),
                    )
                }
            }
            _ => Value::Int(*slot),
        };
        m.insert(RtKey::Str(f.clone()), v);
    }
    Ok(Value::Dict(Arc::new(Mutex::new(m))))
}
