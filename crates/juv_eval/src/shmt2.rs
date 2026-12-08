//! T1 — aplatissement/reconstruction des blocs typés `shmt`
//! (≤150) : `flat` (liste Juv → dims+data row-major) et
//! `get_t`/`unflat` (bloc shm → `Value`).

use super::shm::{err, ptr_of};
use super::shmt::{cell, TM};
use crate::error::EvalError;
use crate::value::Value;
use std::sync::{Arc, Mutex};

/// Passe 1 — `dims` (forme **rectangulaire stricte**) + `dt`
/// (2 dès qu'un Float apparaît). Une feuille non-numérique ou
/// une sous-liste à profondeur de feuille = non rectangulaire.
pub(super) fn scan(
    v: &Value,
    dims: &mut Vec<usize>,
    d: usize,
    dt: &mut i64,
    line: u32,
) -> Result<(), EvalError> {
    match v {
        Value::Int(_) if d == dims.len() => Ok(()),
        Value::Float(_) if d == dims.len() => {
            *dt = 2;
            Ok(())
        }
        Value::List(l) if d < dims.len() + 1 => {
            let l = l.lock().unwrap();
            if d == dims.len() {
                dims.push(l.len());
            } else if dims[d] != l.len() {
                return Err(err("shm_put_t : liste non rectangulaire", line));
            }
            for x in l.iter() {
                scan(x, dims, d + 1, dt, line)?;
            }
            Ok(())
        }
        _ => Err(err("shm_put_t : tenseur rectangulaire attendu", line)),
    }
}

/// Passe 2 — `data` row-major, `dt` connu : Int promu en bits
/// f64 si nécessaire (promotion rétroactive couverte).
pub(super) fn fill(v: &Value, d: usize, nd: usize, dt: i64, data: &mut Vec<i64>) {
    match v {
        Value::Int(i) if d == nd => {
            data.push(if dt == 2 { (*i as f64).to_bits() as i64 } else { *i })
        }
        Value::Float(f) if d == nd => data.push(f.to_bits() as i64),
        Value::List(l) if d < nd => {
            for x in l.lock().unwrap().iter() {
                fill(x, d + 1, nd, dt, data);
            }
        }
        _ => {}
    }
}

/// `shm_get_t("t", off)` → `Value` reconstruite (dtype + dims).
/// Scalaire `Int`/`Float` seul : `shm_put_t` l'exige liste —
/// mais un bloc `[TM|dt|0|x]` relu donne la feuille directement.
pub fn get_t(name: &str, off: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize + 3 > cells {
        return Err(err(format!("shm_get_t : index {off} hors {cells}"), line));
    }
    let o = off as usize;
    let (tm, dt, nd) = unsafe {
        (*cell(p, o), *cell(p, o + 1), *cell(p, o + 2))
    };
    if tm != TM {
        return Err(err("shm_get_t : pas un bloc typé ('TM' absent)", line));
    }
    if !(dt == 1 || dt == 2) || nd < 0 || o + 3 + nd as usize > cells {
        return Err(err("shm_get_t : en-tête corrompu", line));
    }
    let dims: Vec<usize> = (0..nd as usize)
        .map(|k| unsafe { *cell(p, o + 3 + k) } as usize)
        .collect();
    let total: usize = dims.iter().product();
    if o + 3 + dims.len() + total > cells {
        return Err(err("shm_get_t : données hors segment", line));
    }
    let base = o + 3 + dims.len();
    let mut it = (0..total).map(|k| unsafe { *cell(p, base + k) });
    Ok(unflat(&dims, dt, &mut it))
}

/// Reconstruit la liste imbriquée `dims` depuis `it` (row-major).
fn unflat(dims: &[usize], dt: i64, it: &mut impl Iterator<Item = i64>) -> Value {
    if dims.is_empty() {
        let x = it.next().unwrap_or(0);
        return if dt == 2 {
            Value::Float(f64::from_bits(x as u64))
        } else {
            Value::Int(x)
        };
    }
    Value::List(Arc::new(Mutex::new(
        (0..dims[0]).map(|_| unflat(&dims[1..], dt, it)).collect(),
    )))
}
