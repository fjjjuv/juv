//! Metal — réduction `jv_sum` (partiels ≤256 sommés par l'hôte,
//! ordre fixe → déterministe) et matmul `jv_dot` (1 thread /
//! élément de sortie). Auto-validés via les gardes de `mtlops`.

use super::clh::{bytes, unbytes};
use super::mtlops;
use super::mtld::MtlDev;
use std::ffi::c_void;

/// Partiels GPU pour `n` éléments — `esize` = 4 (f32) ou 8 (f64).
fn red_raw(
    dv: &MtlDev,
    lib: usize,
    a: &[u8],
    n: usize,
    esize: usize,
) -> Option<Vec<u8>> {
    let np = n.min(256);
    let chunk = ((n + np - 1) / np) as u32;
    let (nu, ch) = (n as u32, chunk);
    mtlops::raw_run(
        dv,
        lib,
        "jv_sum",
        &[a],
        np * esize,
        &[
            (4, &nu as *const u32 as *const c_void),
            (4, &ch as *const u32 as *const c_void),
        ],
        np,
    )
}

/// `Σ a[i]` f32.
pub fn red32(a: &[f32]) -> Option<f32> {
    let dv = mtlops::dv()?;
    if a.is_empty() || !mtlops::t32_ok() {
        return None;
    }
    let v = red_raw(dv, dv.lib32, bytes(a), a.len(), 4)?;
    let np = a.len().min(256);
    Some(unbytes::<f32>(&v)[..np].iter().sum())
}

/// `Σ a[i]` f64 — seulement si `lib64` (fp64 souvent absent des
/// GPU Apple : le build MSL `double` échoue alors → abstention).
pub fn red64(a: &[f64]) -> Option<f64> {
    let dv = mtlops::dv()?;
    if dv.lib64 == 0 || a.is_empty() || !mtlops::t64_ok() {
        return None;
    }
    let v = red_raw(dv, dv.lib64, bytes(a), a.len(), 8)?;
    let np = a.len().min(256);
    Some(unbytes::<f64>(&v)[..np].iter().sum())
}

/// `a[i]+/×b[i]` f64 — seulement si `lib64`.
pub fn ew64(a: &[f64], b: &[f64], mul: bool) -> Option<Vec<f64>> {
    let dv = mtlops::dv()?;
    if dv.lib64 == 0 {
        return None;
    }
    mtlops::ew64_t(dv, a, b, mul)
}

/// Matmul `a`(m·k) × `b`(k·n) → `m·n` — `jv_dot` 1 thread/élément.
fn dot_raw(
    dv: &MtlDev,
    lib: usize,
    a: &[u8],
    m: usize,
    k: usize,
    b: &[u8],
    n: usize,
    esize: usize,
) -> Option<Vec<u8>> {
    let (mu, ku, nu) = (m as u32, k as u32, n as u32);
    mtlops::raw_run(
        dv,
        lib,
        "jv_dot",
        &[a, b],
        m * n * esize,
        &[
            (4, &mu as *const u32 as *const c_void),
            (4, &ku as *const u32 as *const c_void),
            (4, &nu as *const u32 as *const c_void),
        ],
        m * n,
    )
}

/// `a`(m·k) × `b`(k·n) f64 — exige `lib64`.
pub fn dot64(
    a: &[f64],
    m: usize,
    k: usize,
    b: &[f64],
    n: usize,
) -> Option<Vec<f64>> {
    let dv = mtlops::dv()?;
    if dv.lib64 == 0
        || a.len() != m * k
        || b.len() != k * n
        || m * n == 0
        || !mtlops::t64_ok()
    {
        return None;
    }
    dot_raw(dv, dv.lib64, bytes(a), m, k, bytes(b), n, 8)
        .map(|v| unbytes::<f64>(&v))
}
