//! T1 — list↔segment bulk transfers (`shm_put` list /
//! `shm_getlist`): `[len | data…]` raw i64 in the cells —
//! memmove, no serialization (extracted from `shm.rs`, ≤150).

use crate::error::EvalError;
use crate::value::Value;
use super::shm::{err, os, ptr_of, table};
use std::sync::atomic::{AtomicU64, Ordering};

/// refs @16 — compteur d'attachements inter-processus.
fn refcnt(p: usize) -> &'static AtomicU64 {
    unsafe { &*((p + 16) as *const AtomicU64) }
}

/// `shm_put("t", off, [ints])` — bloc `[len | data…]` aux cellules
/// `off..off+1+len`: one memmove of raw i64, no serialization
/// (zero-copy data: the segment is directly rereadable by a
/// `shm_getlist` from another process — or by plain indexing).
pub fn put_blk(
    name: &str,
    off: i64,
    xs: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize + 1 + xs.len() > cells {
        return Err(err(
            juv_rt::terr!("shm_put block: {} ints out of {cells}", "shm_put bloc : {} ints hors {cells}", xs.len()),
            line,
        ));
    }
    unsafe {
        *((p + 64 + 8 * off as usize) as *mut i64) = xs.len() as i64;
        for (k, v) in xs.iter().enumerate() {
            let Value::Int(i) = v else {
                return Err(err(&juv_rt::terr!("shm_put block: list<int> expected", "shm_put bloc : list<int> attendu"), line));
            };
            *((p + 64 + 8 * (off as usize + 1 + k)) as *mut i64) = *i;
        }
    }
    Ok(Value::None)
}

/// `shm_getlist("t", off)` → `list<int>` relue du bloc `[len|data]`
/// written by `shm_put(..., off, xs)` (this includes another
/// process: the cells' content is shared).
pub fn get_blk(name: &str, off: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize >= cells {
        return Err(err(&juv_rt::terr!("shm_getlist: index {off} out of {cells}", "shm_getlist : index {off} hors {cells}"), line));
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

/// `shm_put("t", i, v)` — writes cell i (int).
pub fn put(name: &str, i: i64, v: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if i < 0 || i as usize >= cells {
        return Err(err(&juv_rt::terr!("shm_put: index {i} out of {cells}", "shm_put : index {i} hors {cells}"), line));
    }
    unsafe { *((p + 64 + 8 * i as usize) as *mut i64) = v };
    Ok(Value::None)
}

/// `shm_get("t", i)` → int of cell i.
pub fn get(name: &str, i: i64, line: u32) -> Result<Value, EvalError> {
    let (p, cells) = ptr_of(name, line)?;
    if i < 0 || i as usize >= cells {
        return Err(err(&juv_rt::terr!("shm_get: index {i} out of {cells}", "shm_get : index {i} hors {cells}"), line));
    }
    Ok(Value::Int(unsafe {
        *((p + 64 + 8 * i as usize) as *const i64)
    }))
}

/// `shm_close("t")` — détache ce processus : −1 ref atomique,
/// unmap + fermeture du handle ; 0 restant → `shm_unlink` POSIX
/// (Windows: the object dies on its own once all handles close).
/// Returns the number of remaining attachments.
pub fn close(name: &str, line: u32) -> Result<Value, EvalError> {
    let Some((h, p, c)) = table().remove(name) else {
        return Err(err(&juv_rt::terr!("shm_close '{name}': not attached", "shm_close '{name}' : non attaché"), line));
    };
    crate::shmt::drop_pid(p);
    let left = refcnt(p).fetch_sub(1, Ordering::Relaxed) - 1;
    os::unmap(p, 64 + 8 * c);
    os::closeh(h);
    if left == 0 {
        os::unlink(name);
    }
    Ok(Value::Int(left as i64))
}

/// `shm_refs("t")` → nb of live attachments (all processes) —
/// read-only, doesn't attach.
pub fn refs(name: &str, line: u32) -> Result<Value, EvalError> {
    if let Some(&(_, p, _)) = table().get(name) {
        return Ok(Value::Int(refcnt(p).load(Ordering::Relaxed) as i64));
    }
    let Some((_h, p1)) = os::map(name, 64, false) else {
        return Err(err(&juv_rt::terr!("shm '{name}': missing segment", "shm '{name}' : segment absent"), line));
    };
    let ok = unsafe { *(p1 as *const u32) } == 0x4D48534A;
    let r = if ok { unsafe { *((p1 + 16) as *const i64) } } else { -1 };
    os::unmap(p1, 64);
    os::closeh(_h);
    if !ok {
        return Err(err(&juv_rt::terr!("shm '{name}': invalid segment", "shm '{name}' : segment invalide"), line));
    }
    Ok(Value::Int(r))
}

/// `shm_free("t")` — libération forcée : détachement local s'il y
/// place + POSIX `shm_unlink` (Windows: closing all local
/// handles — the object dies when other processes
/// also close). Other attaches' content becomes stale.
pub fn free(name: &str, line: u32) -> Result<Value, EvalError> {
    // Attaché localement → le segment existe par définition :
    // on détache sans sonder (shm_open peut broncher sur
    // certaines plateformes pour un objet qu'on détient déjà).
    if let Some((h, p, c)) = table().remove(name) {
        refcnt(p).store(0, Ordering::Relaxed);
        os::unmap(p, 64 + 8 * c);
        os::closeh(h);
        os::unlink(name);
        return Ok(Value::Bool(true));
    }
    // Non attaché : sonde — absent → erreur ; Windows: after
    // the local close the object may die — probe before unlink.
    let Some((_h, p1)) = os::map(name, 64, false) else {
        return Err(err(&juv_rt::terr!("shm_free '{name}': missing segment", "shm_free '{name}' : segment absent"), line));
    };
    os::unmap(p1, 64);
    os::closeh(_h);
    os::unlink(name);
    Ok(Value::Bool(true))
}
