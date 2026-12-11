//! T1 — typed Arrow/TMAD layout in shm + pid registry.
//!
//! Typed block at `off`: `['TM' | dtype | ndim | dims… | data…]`
//! — dtype 1=i64 / 2=f64 (bits), dims = forme n-dim, data
//! row-major. Self-describing: `shm_get_t` rebuilds the
//! nested list without knowing the shape in advance.
//!
//! Registre de pids : header octets 24..63 = 5 slots u64 — un
//! attach notes its pid there; `shm_sweep` reclaims refs from
//! dead pids (process killed without `shm_close`).

use super::shm::{err, ptr_of};
use crate::error::EvalError;
use crate::value::Value;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) const TM: i64 = 0x4D54; // 'TM' — marqueur de bloc typé
const REG: usize = 24; // base du registre de pids (5 × u64)
const SLOTS: usize = 5;

pub(super) fn cell(p: usize, i: usize) -> *mut i64 {
    (p + 64 + 8 * i) as *mut i64
}
fn slot(p: usize, k: usize) -> &'static AtomicU64 {
    unsafe { &*((p + REG + 8 * k) as *const AtomicU64) }
}
fn refcnt(p: usize) -> &'static AtomicU64 {
    unsafe { &*((p + 16) as *const AtomicU64) }
}

/// Attach → claims a free registry slot (CAS);
/// already registered → nothing (idempotent — `sweep` calls it).
/// Full registry = untracked attachment (documented limit).
pub fn claim_pid(p: usize) {
    let me = std::process::id() as u64;
    if (0..SLOTS).any(|k| slot(p, k).load(Ordering::Acquire) == me) {
        return;
    }
    for k in 0..SLOTS {
        if slot(p, k)
            .compare_exchange(0, me, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            return;
        }
    }
}

/// Detach → frees ITS slot (clean close or sweep).
pub fn drop_pid(p: usize) {
    let me = std::process::id() as u64;
    for k in 0..SLOTS {
        let _ = slot(p, k).compare_exchange(me, 0, Ordering::AcqRel, Ordering::Acquire);
    }
}

/// `shm_sweep("t")` → nb of reclaimed refs. For each dead pid:
/// frees the slot + decrements refs (the ghost attachment).
pub fn sweep(name: &str, line: u32) -> Result<Value, EvalError> {
    let (p, _) = ptr_of(name, line)?;
    let mut n = 0i64;
    for k in 0..SLOTS {
        let pid = slot(p, k).load(Ordering::Acquire);
        if pid != 0 && !alive(pid) && slot(p, k)
            .compare_exchange(pid, 0, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            refcnt(p).fetch_sub(1, Ordering::Release);
            n += 1;
        }
    }
    // sweep attaches too → its own slot may be reclaimed;
    // re-register it (idempotent claim on a taken slot).
    claim_pid(p);
    Ok(Value::Int(n))
}

/// pid alive? Conservative: any doubt → alive (never
/// réclamation erronée). POSIX `kill -0` ; Windows `tasklist`.
fn alive(pid: u64) -> bool {
    if pid == std::process::id() as u64 {
        return true;
    }
    #[cfg(windows)]
    {
        match std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
        {
            Ok(o) => String::from_utf8_lossy(&o.stdout)
                .contains(&pid.to_string()),
            Err(_) => true,
        }
    }
    #[cfg(not(windows))]
    {
        match std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
        {
            Ok(s) => s.success(),
            Err(_) => true,
        }
    }
}

/// `shm_put_t("t", off, tensor)` — (nested) list of ints or
/// nums; mixed int/float → f64 dtype with promotion.
pub fn put_t(name: &str, off: i64, v: &Value, line: u32) -> Result<Value, EvalError> {
    let mut dims = Vec::new();
    let mut dt = 1i64; // 1=i64, 2=f64
    super::shmt2::scan(v, &mut dims, 0, &mut dt, line)?;
    let mut data = Vec::new();
    super::shmt2::fill(v, 0, dims.len(), dt, &mut data);
    let need = 3 + dims.len() + data.len();
    let (p, cells) = ptr_of(name, line)?;
    if off < 0 || off as usize + need > cells {
        return Err(err(&juv_rt::terr!("shm_put_t: {need} cells out of {cells}", "shm_put_t : {need} cellules hors {cells}"), line));
    }
    unsafe {
        *cell(p, off as usize) = TM;
        *cell(p, off as usize + 1) = dt;
        *cell(p, off as usize + 2) = dims.len() as i64;
        for (k, &d) in dims.iter().enumerate() {
            *cell(p, off as usize + 3 + k) = d as i64;
        }
        for (k, &x) in data.iter().enumerate() {
            *cell(p, off as usize + 3 + dims.len() + k) = x;
        }
    }
    Ok(Value::None)
}
