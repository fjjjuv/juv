//! Helpers OpenCL bas niveau — conversions octets↔typés, launch
//! ew générique (`cld::run1`), garde d'auto-validation `gate`.
//! Partagé entre `clops` (ew) et `clops2` (red/dot/f64).

use super::cld::{self, ClDev};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};

/// Slice typée → octets (les kernels voient des tableaux bruts).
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

/// `a[i] OP b[i]` — `name`/`sz` choisis par le caller typé.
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

/// Garde d'auto-validation : premier appel → vérifs réelles ;
/// `false` = backend mort pour ce dtype (le caller retombe CPU).
pub fn gate(t: &AtomicU8, checks: impl FnOnce() -> [bool; 2]) -> bool {
    if t.load(Ordering::Relaxed) == 0 {
        let [a, b] = checks();
        t.store(if a && b { 1 } else { 2 }, Ordering::Relaxed);
    }
    t.load(Ordering::Relaxed) == 1
}

/// Vérif unitaire pour `gate` : `ew(a,b)` sur `prog32`.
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

/// Relais `cld::run1` pour `clops2`.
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
