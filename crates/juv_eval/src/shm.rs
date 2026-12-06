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

fn table() -> MutexGuard<'static, HashMap<String, (usize, usize, usize)>> {
    SHM.get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
}

#[cfg(windows)]
mod os {
    extern "system" {
        fn CreateFileMappingW(f: isize, a: usize, p: u32, hi: u32, lo: u32, n: *const u16) -> isize;
        fn OpenFileMappingW(acc: u32, inh: i32, n: *const u16) -> isize;
        fn MapViewOfFile(h: isize, acc: u32, hi: u32, lo: u32, n: usize) -> *mut u8;
        fn UnmapViewOfFile(p: *mut u8) -> i32;
    }
    pub fn unmap(p: usize) {
        unsafe { UnmapViewOfFile(p as *mut u8) };
    }
    const RW: u32 = 0x4; // PAGE_READWRITE
    const ACC: u32 = 0xF001F; // FILE_MAP_ALL_ACCESS
    fn wide(n: &str) -> Vec<u16> {
        n.encode_utf16().chain(std::iter::once(0)).collect()
    }
    /// `(handle, ptr)` — `create` sinon `open`.
    pub fn map(name: &str, size: usize, create: bool) -> Option<(usize, usize)> {
        let w = wide(name);
        let h = unsafe {
            if create {
                CreateFileMappingW(-1, 0, RW, 0, size as u32, w.as_ptr())
            } else {
                OpenFileMappingW(ACC, 0, w.as_ptr())
            }
        };
        if h == 0 || h == -1 {
            return None;
        }
        let p = unsafe { MapViewOfFile(h, ACC, 0, 0, size) };
        if p.is_null() {
            return None;
        }
        Some((h as usize, p as usize))
    }
}

#[cfg(unix)]
mod os {
    extern "C" {
        fn shm_open(n: *const i8, f: i32, m: u32) -> i32;
        fn ftruncate(fd: i32, l: i64) -> i32;
        fn mmap(a: usize, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
        fn munmap(a: *mut u8, l: usize) -> i32;
    }
    pub fn unmap(p: usize) {
        unsafe { munmap(p as *mut u8, 64) };
    }
    pub fn map(name: &str, size: usize, create: bool) -> Option<(usize, usize)> {
        let c = std::ffi::CString::new(format!("/juv_{name}")).ok()?;
        let fd = unsafe { shm_open(c.as_ptr(), 0o102, 0o600) }; // O_CREAT|O_RDWR
        if fd < 0 {
            return None;
        }
        if create {
            unsafe { ftruncate(fd, size as i64) };
        }
        let p = unsafe { mmap(0, size, 3, 1, fd, 0) }; // RW, SHARED
        if p.is_null() || p as isize == -1 {
            return None;
        }
        Some((fd as usize, p as usize))
    }
}

#[cfg(not(any(windows, unix)))]
mod os {
    pub fn map(_: &str, _: usize, _: bool) -> Option<(usize, usize)> {
        None
    }
    pub fn unmap(_: usize) {}
}

fn err(msg: impl Into<String>, line: u32) -> EvalError {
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
    // Header : magic JSHM + nb cellules (pos 8) pour l'ouvreur.
    unsafe {
        *(p as *mut u32) = 0x4D48534A; // "JSHM"
        *((p as usize + 8) as *mut u64) = cells as u64;
    }
    table().insert(name.to_string(), (h, p, cells));
    Ok(Value::Bool(true))
}

/// Pointeur sur les cellules — crée le segment si absent (open via
/// la table locale ou `OpenFileMapping`/open POSIX).
fn ptr_of(name: &str, line: u32) -> Result<(usize, usize), EvalError> {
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
    let Some((h, p)) = os::map(name, 64 + 8 * cells, false) else {
        return Err(err(format!("shm '{name}' : remap impossible"), line));
    };
    table().insert(name.to_string(), (h, p, cells));
    Ok((p, cells))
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
