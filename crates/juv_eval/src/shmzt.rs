//! M5 — accès **zéro-copie** aux blocs TMAD de la shm : `shm_tptr`
//! rend le pointeur brut des données (un `Int` — l'ABI codegen/
//! `foreign` i64 le passe tel quel à C : le C indexe DANS le
//! segment, aucune recopie de liste) ; `shm_tinfo` rend
//! `[dtype, ndim, dims…]` pour que l'appelant borne lui-même.

use super::shm::{err, ptr_of};
use super::shmt::{cell, TM};
use crate::error::EvalError;
use crate::value::Value;
use std::sync::{Arc, Mutex};

/// En-tête validé → (ptr base, nb cellules, dt, base data, nd).
/// Toutes les erreurs sont bornées et en français.
fn header(name: &str, off: i64, line: u32)
    -> Result<(usize, usize, i64, usize, i64), EvalError>
{
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize + 3 > cells {
        return Err(err(format!("shm_tptr : index {off} hors {cells}"), line));
    }
    let o = off as usize;
    let (tm, dt, nd) = unsafe {
        (*cell(p, o), *cell(p, o + 1), *cell(p, o + 2))
    };
    if tm != TM {
        return Err(err("shm_tptr : pas un bloc typé ('TM' absent)", line));
    }
    if !(dt == 1 || dt == 2) || nd < 0 || o + 3 + nd as usize > cells {
        return Err(err("shm_tptr : en-tête corrompu", line));
    }
    let dims_total: i64 = (0..nd)
        .map(|k| unsafe { *cell(p, o + 3 + k as usize) })
        .product();
    let base = o + 3 + nd as usize;
    if dims_total < 0 || base + dims_total as usize > cells {
        return Err(err("shm_tptr : données hors segment", line));
    }
    Ok((p, cells, dt, base, nd))
}

/// `shm_tptr("t", off)` → `Int` pointeur brut sur la première
/// case de données du bloc typé (`i64*` si dtype 1, bits `f64`
/// si dtype 2 — le lecteur C caste selon `shm_tinfo`).
/// AUCUNE COPIE : le pointeur vit dans le segment partagé —
/// invalide après `shm_close` (documenté, le C doit borner).
pub fn tptr(name: &str, off: i64, line: u32) -> Result<Value, EvalError> {
    let (p, _, _, base, _) = header(name, off, line)?;
    Ok(Value::Int(cell(p, base) as i64))
}

/// `shm_tinfo("t", off)` → `[dtype, ndim, d0, d1, …]` (ints) —
/// le receveur calcule `prod(dims)` pour borner le pointeur.
pub fn tinfo(name: &str, off: i64, line: u32) -> Result<Value, EvalError> {
    let (p, _, dt, base, nd) = header(name, off, line)?;
    let o = off as usize;
    let mut v = vec![
        Value::Int(dt),
        Value::Int(nd),
    ];
    for k in 0..nd as usize {
        v.push(Value::Int(unsafe { *cell(p, o + 3 + k) }));
    }
    let _ = base;
    Ok(Value::List(Arc::new(Mutex::new(v))))
}
