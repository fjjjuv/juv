//! M5 — **zero-copy** access to TMAD blocks in shm: `shm_tptr`
//! returns the data's raw pointer (an `Int` — the codegen/
//! `foreign` i64 ABI passes it as-is to C: the C indexes INTO the
//! segment, no list copy); `shm_tinfo` returns
//! `[dtype, ndim, dims…]` so the caller bounds it itself.

use super::shm::{err, ptr_of};
use super::shmt::{cell, TM};
use crate::error::EvalError;
use crate::value::Value;
use std::sync::{Arc, Mutex};

/// Header validated → (base ptr, nb cells, dt, data base, nd).
/// All errors are bounded.
fn header(name: &str, off: i64, line: u32)
    -> Result<(usize, usize, i64, usize, i64), EvalError>
{
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize + 3 > cells {
        return Err(err(&juv_rt::terr!("shm_tptr: index {off} out of {cells}", "shm_tptr : index {off} hors {cells}"), line));
    }
    let o = off as usize;
    let (tm, dt, nd) = unsafe {
        (*cell(p, o), *cell(p, o + 1), *cell(p, o + 2))
    };
    if tm != TM {
        return Err(err(&juv_rt::terr!("shm_tptr: not a typed block (missing 'TM')", "shm_tptr : pas un bloc typé ('TM' absent)"), line));
    }
    if !(dt == 1 || dt == 2) || nd < 0 || o + 3 + nd as usize > cells {
        return Err(err(&juv_rt::terr!("shm_tptr: corrupted header", "shm_tptr : en-tête corrompu"), line));
    }
    let dims_total: i64 = (0..nd)
        .map(|k| unsafe { *cell(p, o + 3 + k as usize) })
        .product();
    let base = o + 3 + nd as usize;
    if dims_total < 0 || base + dims_total as usize > cells {
        return Err(err(&juv_rt::terr!("shm_tptr: data out of segment", "shm_tptr : données hors segment"), line));
    }
    Ok((p, cells, dt, base, nd))
}

/// `shm_tptr("t", off)` → `Int` raw pointer to the first
/// case de données du bloc typé (`i64*` si dtype 1, bits `f64`
/// if dtype 2 — the C reader casts per `shm_tinfo`).
/// NO COPY: the pointer lives in the shared segment —
/// invalid after `shm_close` (documented, the C must bound).
pub fn tptr(name: &str, off: i64, line: u32) -> Result<Value, EvalError> {
    let (p, _, _, base, _) = header(name, off, line)?;
    Ok(Value::Int(cell(p, base) as i64))
}

/// `shm_tinfo("t", off)` → `[dtype, ndim, d0, d1, …]` (ints) —
/// the receiver computes `prod(dims)` to bound the pointer.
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
