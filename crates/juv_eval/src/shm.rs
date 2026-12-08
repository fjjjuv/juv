//! T1 — mémoire partagée nommée zéro-copie (TMAD couche 3).
//! `shm_init("t", n)` crée un segment nommé de `64 + 8n` octets
//! (header 64 réservé au format TMAD, n cellules i64) ; `shm_put`/
//! `shm_get` lisent/écrivent par **mémoire commune** — un second
//! processus `juv` (ou toute app sachant `shm_open`/`OpenFileMapping`)
//! voit les mêmes octets sans copie ni sérialisation.
//! Windows : `CreateFileMappingW`/`MapViewOfFile`/`OpenFileMappingW`.
//! POSIX : `shm_open`/`mmap`/`ftruncate` (libc, zéro dépendance).

use crate::error::EvalError;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// nom → (handle/os-obj, pointeur, nb cellules). Le handle garde le
/// segment vivant dans ce processus (dernier détachement = mort).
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
        return Err(err(format!("shm_init '{name}' : échec système"), line));
    };
    unsafe { std::ptr::write_bytes(p as *mut u8, 0, size) };
    // Header : magic JSHM, nb cellules (pos 8), refs (pos 16) —
    // le créateur détient 1 attachement.
    unsafe {
        *(p as *mut u32) = 0x4D48534A; // "JSHM"
        *((p as usize + 8) as *mut u64) = cells as u64;
        *((p as usize + 16) as *mut u64) = 1;
    }
    crate::shmt::claim_pid(p); // registre de pids (header 24..63)
    table().insert(name.to_string(), (h, p, cells));
    Ok(Value::Bool(true))
}

/// Pointeur sur les cellules — crée le segment si absent (open via
/// la table locale ou `OpenFileMapping`/open POSIX).
pub(super) fn ptr_of(name: &str, line: u32) -> Result<(usize, usize), EvalError> {
    if let Some(&(_, p, c)) = table().get(name) {
        return Ok((p, c));
    }
    // Ouverture d'un segment créé par un AUTRE processus : mappe
    // le header (64 o), lit le nb de cellules, unmappe, remappe la
    // totalité — accéder au-delà d'une view mappée = faute.
    let Some((_h1, p1)) = os::map(name, 64, false) else {
        return Err(err(format!("shm '{name}' : segment absent"), line));
    };
    let magic = unsafe { *(p1 as *const u32) };
    if magic != 0x4D48534A {
        os::unmap(p1);
        return Err(err(format!("shm '{name}' : segment invalide"), line));
    }
    let cells = unsafe { *((p1 as usize + 8) as *const u64) } as usize;
    os::unmap(p1);
    os::closeh(_h1);
    let Some((h, p)) = os::map(name, 64 + 8 * cells, false) else {
        return Err(err(format!("shm '{name}' : remap impossible"), line));
    };
    // Attachement réussi → +1 ref (atomique — partagé entre OS).
    unsafe {
        (*((p + 16) as *const std::sync::atomic::AtomicU64))
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    crate::shmt::claim_pid(p);
    table().insert(name.to_string(), (h, p, cells));
    Ok((p, cells))
}
