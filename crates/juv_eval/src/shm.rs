//! T1 — mémoire partagée nommée zéro-copie (TMAD couche 3).
//! `shm_init("t", n)` creates a named segment of `64 + 8n` bytes
//! (header 64 réservé au format TMAD, n cellules i64) ; `shm_put`/
//! `shm_get` read/write by **shared memory** — a second
//! `juv` process (or any app knowing `shm_open`/`OpenFileMapping`)
//! sees the same bytes with no copy or serialization.
//! Windows : `CreateFileMappingW`/`MapViewOfFile`/`OpenFileMappingW`.
//! POSIX : `shm_open`/`mmap`/`ftruncate` (libc, zéro dépendance).

use crate::error::EvalError;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// name → (handle/os-obj, pointer, nb cells). The handle keeps the
/// segment alive in this process (last detach = death).
static SHM: OnceLock<Mutex<HashMap<String, (usize, usize, usize)>>> =
    OnceLock::new();

pub(super) fn table() -> MutexGuard<'static, HashMap<String, (usize, usize, usize)>> {
    SHM.get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
}

/// Primitives OS (map/unmap/closeh/unlink) — `shmos.rs`.
pub(super) use crate::shmos::imp as os;

pub(super) fn err(msg: impl Into<String>, line: u32) -> EvalError {
    EvalError::new(msg.into(), line)
}

/// `shm_init("t", n)` → `true` ; segment `[64 + 8n]` octets créé.
pub fn init(name: &str, n: i64, line: u32) -> Result<Value, EvalError> {
    if n <= 0 || n > 1 << 26 {
        return Err(err("shm_init : taille 1..64M cellules", line));
    }
    let cells = n as usize;
    let size = 64 + 8 * cells;
    let Some((h, p)) = os::map(name, size, true) else {
        return Err(err(&juv_rt::terr!("shm_init '{name}': system failure", "shm_init '{name}' : échec système"), line));
    };
    unsafe { std::ptr::write_bytes(p as *mut u8, 0, size) };
    // Header : magic JSHM, nb cellules (pos 8), refs (pos 16) —
    // the creator holds 1 attachment.
    unsafe {
        *(p as *mut u32) = 0x4D48534A; // "JSHM"
        *((p as usize + 8) as *mut u64) = cells as u64;
        *((p as usize + 16) as *mut u64) = 1;
    }
    crate::shmt::claim_pid(p); // registre de pids (header 24..63)
    table().insert(name.to_string(), (h, p, cells));
    Ok(Value::Bool(true))
}

/// Pointer to the cells — creates the segment if absent (open via
/// the local table or `OpenFileMapping`/POSIX open).
pub(super) fn ptr_of(name: &str, line: u32) -> Result<(usize, usize), EvalError> {
    if let Some(&(_, p, c)) = table().get(name) {
        return Ok((p, c));
    }
    // Opening a segment created by ANOTHER process: maps
    // the header (64 o), reads the cell count, unmaps, remaps
    // everything — accessing beyond a mapped view = fault.
    let Some((_h1, p1)) = os::map(name, 64, false) else {
        return Err(err(&juv_rt::terr!("shm '{name}': missing segment", "shm '{name}' : segment absent"), line));
    };
    let magic = unsafe { *(p1 as *const u32) };
    if magic != 0x4D48534A {
        os::unmap(p1, 64);
        return Err(err(&juv_rt::terr!("shm '{name}': invalid segment", "shm '{name}' : segment invalide"), line));
    }
    let cells = unsafe { *((p1 as usize + 8) as *const u64) } as usize;
    os::unmap(p1, 64);
    os::closeh(_h1);
    let Some((h, p)) = os::map(name, 64 + 8 * cells, false) else {
        return Err(err(&juv_rt::terr!("shm '{name}': remap failed", "shm '{name}' : remap impossible"), line));
    };
    // Successful attach → +1 ref (atomic — shared across OSes).
    unsafe {
        (*((p + 16) as *const std::sync::atomic::AtomicU64))
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    crate::shmt::claim_pid(p);
    table().insert(name.to_string(), (h, p, cells));
    Ok((p, cells))
}
