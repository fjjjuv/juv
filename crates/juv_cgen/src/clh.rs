//! Low-level OpenCL helpers — bytes↔typed conversions, generic
//! ew launch (`cld::run1`), `gate` self-validation guard.
//! Shared between `clops` (ew) and `clops2` (red/dot/f64).

use super::cld::{self, ClDev};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};

/// Typed slice → bytes (kernels see raw arrays).
pub fn bytes<T>(v: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            v.as_ptr() as *const u8,
            std::mem::size_of_val(v),
        )
    }
}

pub fn unbytes<T: Copy>(v: &[u8]) -> Vec<T> {
    unsafe {
        std::slice::from_raw_parts(
            v.as_ptr() as *const T,
            v.len() / std::mem::size_of::<T>(),
        )
        .to_vec()
    }
}

/// `a[i] OP b[i]` — `name`/`sz` chosen by the typed caller.
pub fn ew(
    dv: &ClDev,
    prog: usize,
    name: &str,
    a: &[u8],
    b: &[u8],
    n: usize,
) -> Option<Vec<u8>> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let nu = n as u32;
    cld::run1(
        dv,
        prog,
        name,
        &[a, b],
        a.len(),
        &[(4, &nu as *const u32 as *const c_void)],
        n.max(1),
    )
}

/// Self-validation guard: first call → real checks;
/// `false` = backend dead for this dtype (caller falls back to CPU).
pub fn gate(t: &AtomicU8, checks: impl FnOnce() -> [bool; 2]) -> bool {
    if t.load(Ordering::Relaxed) == 0 {
        let [a, b] = checks();
        t.store(if a && b { 1 } else { 2 }, Ordering::Relaxed);
    }
    t.load(Ordering::Relaxed) == 1
}

/// Unit check for `gate`: `ew(a,b)` on `prog32`.
pub fn ew_chk<T: Copy + PartialEq>(
    dv: &ClDev,
    a: &[T],
    b: &[T],
    want: &[T],
    name: &str,
) -> bool {
    ew(dv, dv.prog32, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<T>(&v) == want)
        .unwrap_or(false)
}

/// `cld::run1` relay for `clops2`.
pub fn raw_run(
    dv: &ClDev,
    prog: usize,
    name: &str,
    ins: &[&[u8]],
    osize: usize,
    extra: &[(usize, *const c_void)],
    nthr: usize,
) -> Option<Vec<u8>> {
    cld::run1(dv, prog, name, ins, osize, extra, nthr)
}
