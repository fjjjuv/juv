//! T1 — transferts bloc liste↔segment (`shm_put` liste /
//! `shm_getlist`) : `[len | data…]` d'i64 bruts dans les cellules
//! — memmove, pas de sérialisation (extraits de `shm.rs`, ≤150).

use crate::error::EvalError;
use crate::value::Value;
use super::shm::{err, ptr_of};

/// `shm_put("t", off, [ints])` — bloc `[len | data…]` aux cellules
/// `off..off+1+len` : un memmove d'i64 bruts, pas de sérialisation
/// (zéro-copie données : le segment est directement relisible par
/// un `shm_getlist` d'un autre processus — ou par index simples).
pub fn put_blk(
    name: &str,
    off: i64,
    xs: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize + 1 + xs.len() > cells {
        return Err(err(
            format!("shm_put bloc : {} ints hors {cells}", xs.len()),
            line,
        ));
    }
    unsafe {
        *((p + 64 + 8 * off as usize) as *mut i64) = xs.len() as i64;
        for (k, v) in xs.iter().enumerate() {
            let Value::Int(i) = v else {
                return Err(err("shm_put bloc : list<int> attendu", line));
            };
            *((p + 64 + 8 * (off as usize + 1 + k)) as *mut i64) = *i;
        }
    }
    Ok(Value::None)
}

/// `shm_getlist("t", off)` → `list<int>` relue du bloc `[len|data]`
/// écrit par `shm_put(..., off, xs)` (cela inclut un autre
/// processus : le contenu des cellules est commun).
pub fn get_blk(name: &str, off: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize >= cells {
        return Err(err(format!("shm_getlist : index {off} hors {cells}"), line));
    }
    let n = unsafe { *((p + 64 + 8 * off as usize) as *const i64) };
    if n < 0 || off as usize + 1 + n as usize > cells {
        return Err(err(format!("shm_getlist : bloc corrompu ({n})"), line));
    }
    let xs = (0..n as usize)
        .map(|k| {
            Value::Int(unsafe {
                *((p + 64 + 8 * (off as usize + 1 + k)) as *const i64)
            })
        })
        .collect::<Vec<_>>();
    Ok(Value::list(xs))
}

/// `shm_put("t", i, v)` — écrit la cellule i (int).
pub fn put(name: &str, i: i64, v: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if i < 0 || i as usize >= cells {
        return Err(err(format!("shm_put : index {i} hors {cells}"), line));
    }
    unsafe { *((p + 64 + 8 * i as usize) as *mut i64) = v };
    Ok(Value::None)
}

/// `shm_get("t", i)` → int de la cellule i.
pub fn get(name: &str, i: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if i < 0 || i as usize >= cells {
        return Err(err(format!("shm_get : index {i} hors {cells}"), line));
    }
    Ok(Value::Int(unsafe {
        *((p + 64 + 8 * i as usize) as *const i64)
    }))
}
