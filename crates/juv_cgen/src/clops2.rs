//! OpenCL — réduction `jv_sum` (partiels ≤256 sommés par l'hôte,
//! ordre fixe → déterministe) et matmul `jv_dot` (1 thread /
//! élément de sortie). Auto-validés via les gardes de `clops`.

use super::cld::ClDev;
use super::clh;
use super::clops;
use std::ffi::c_void;

/// Partiels GPU pour `n` éléments — `esize` = 4 (f32) ou 8 (f64).
fn red_raw(
    dv: &ClDev,
    prog: usize,
    a: &[u8],
    n: usize,
    esize: usize,
) -> Option<Vec<u8>> {
    let np = n.min(256);
    let chunk = ((n + np - 1) / np) as u32;
    let (nu, ch) = (n as u32, chunk);
    clh::raw_run(
        dv,
        prog,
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
    let dv = clops::dv()?;
    if a.is_empty() || !clops::t32_ok() {
        return None;
    }
    let v = red_raw(dv, dv.prog32, clh::bytes(a), a.len(), 4)?;
    let np = a.len().min(256);
    Some(clh::unbytes::<f32>(&v)[..np].iter().sum())
}

/// `Σ a[i]` f64 — exige `cl_khr_fp64` (pas sur GeForce 210).
pub fn red64(a: &[f64]) -> Option<f64> {
    let dv = clops::dv()?;
    if dv.prog64 == 0 || a.is_empty() || !clops::t64_ok() {
        return None;
    }
    let v = red_raw(dv, dv.prog64, clh::bytes(a), a.len(), 8)?;
    let np = a.len().min(256);
    Some(clh::unbytes::<f64>(&v)[..np].iter().sum())
}

/// Matmul `a`(m·k) × `b`(k·n) → `m·n` — `jv_dot` 1 thread/élément.
fn dot_raw(
    dv: &ClDev,
    prog: usize,
    a: &[u8],
    m: usize,
    k: usize,
    b: &[u8],
    n: usize,
    esize: usize,
) -> Option<Vec<u8>> {
    let (mu, ku, nu) = (m as u32, k as u32, n as u32);
    clh::raw_run(
        dv,
        prog,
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

/// `a[i]+/×b[i]` f64 — seulement si `cl_khr_fp64` (pas sur 210).
pub fn ew64(a: &[f64], b: &[f64], mul: bool) -> Option<Vec<f64>> {
    let dv = clops::dv()?;
    if dv.prog64 == 0 {
        return None;
    }
    super::clops::ew64_t(dv, a, b, mul)
}

/// `a`(m·k) × `b`(k·n) f64 — exige `cl_khr_fp64`.
pub fn dot64(
    a: &[f64],
    m: usize,
    k: usize,
    b: &[f64],
    n: usize,
) -> Option<Vec<f64>> {
    let dv = clops::dv()?;
    if dv.prog64 == 0
        || a.len() != m * k
        || b.len() != k * n
        || m * n == 0
        || !clops::t64_ok()
    {
        return None;
    }
    dot_raw(dv, dv.prog64, clh::bytes(a), m, k, clh::bytes(b), n, 8)
        .map(|v| clh::unbytes::<f64>(&v))
}
