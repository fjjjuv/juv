//! Dispatch CUDA typé — contrat identique à `clops`/`gpu.rs` :
//! `None` → CPU reprend ; auto-validation au 1er appel (le
//! résultat réel est vérifié, échec → backend marqué mort).
//! Inactif sur GeForce 210 (CC 1.2 < 3.0 → `cud::dv` = None).

use super::cud::{self, CuDev};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};

static T32: AtomicU8 = AtomicU8::new(0);
static T64: AtomicU8 = AtomicU8::new(0);
static TI: AtomicU8 = AtomicU8::new(0);

fn bytes<T>(v: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            v.as_ptr() as *const u8,
            std::mem::size_of_val(v),
        )
    }
}

fn unbytes<T: Copy>(v: &[u8]) -> Vec<T> {
    unsafe {
        std::slice::from_raw_parts(
            v.as_ptr() as *const T,
            v.len() / std::mem::size_of::<T>(),
        )
        .to_vec()
    }
}

/// `a[i] OP b[i]` — `n` éléments, sortie même taille que `a`.
fn ew(dv: &CuDev, name: &str, a: &[u8], b: &[u8], n: usize) -> Option<Vec<u8>> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let n64 = n as u64;
    cud::run(dv, name, &[a, b], a.len(), &[&n64 as *const u64 as *const c_void], n)
}

pub fn ew32(a: &[f32], b: &[f32], mul: bool) -> Option<Vec<f32>> {
    let dv = cud::dv()?;
    if T32.load(Ordering::Relaxed) == 0 {
        let add = ew(dv, "jv_add", bytes(&[1., 2., 3.]), bytes(&[4., 5., 6.]), 3)
            .map(|v| unbytes::<f32>(&v) == vec![5., 7., 9.])
            .unwrap_or(false);
        let mu = ew(dv, "jv_mul", bytes(&[1.5, -2.]), bytes(&[2., 3.]), 2)
            .map(|v| unbytes::<f32>(&v) == vec![3., -6.])
            .unwrap_or(false);
        T32.store(if add && mu { 1 } else { 2 }, Ordering::Relaxed);
    }
    if T32.load(Ordering::Relaxed) != 1 {
        return None;
    }
    ew(dv, if mul { "jv_mul" } else { "jv_add" }, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<f32>(&v))
}

pub fn ewi(a: &[i32], b: &[i32], mul: bool) -> Option<Vec<i32>> {
    let dv = cud::dv()?;
    if TI.load(Ordering::Relaxed) == 0 {
        let add = ew(dv, "jv_addi", bytes(&[1, 2, 3]), bytes(&[4, 5, 6]), 3)
            .map(|v| unbytes::<i32>(&v) == vec![5, 7, 9])
            .unwrap_or(false);
        let mu = ew(dv, "jv_muli", bytes(&[3, -2]), bytes(&[2, 5]), 2)
            .map(|v| unbytes::<i32>(&v) == vec![6, -10])
            .unwrap_or(false);
        TI.store(if add && mu { 1 } else { 2 }, Ordering::Relaxed);
    }
    if TI.load(Ordering::Relaxed) != 1 {
        return None;
    }
    ew(dv, if mul { "jv_muli" } else { "jv_addi" }, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<i32>(&v))
}

pub fn ew64(a: &[f64], b: &[f64], mul: bool) -> Option<Vec<f64>> {
    let dv = cud::dv()?;
    if T64.load(Ordering::Relaxed) == 0 {
        let add = ew(dv, "jv_addd", bytes(&[1., 2., 3.]), bytes(&[4., 5., 6.]), 3)
            .map(|v| unbytes::<f64>(&v) == vec![5., 7., 9.])
            .unwrap_or(false);
        let mu = ew(dv, "jv_muld", bytes(&[1.5, -2.]), bytes(&[2., 3.]), 2)
            .map(|v| unbytes::<f64>(&v) == vec![3., -6.])
            .unwrap_or(false);
        T64.store(if add && mu { 1 } else { 2 }, Ordering::Relaxed);
    }
    if T64.load(Ordering::Relaxed) != 1 {
        return None;
    }
    ew(dv, if mul { "jv_muld" } else { "jv_addd" }, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<f64>(&v))
}

pub(super) fn t32_ok() -> bool {
    if T32.load(Ordering::Relaxed) == 0 {
        ew32(&[1.], &[1.], false);
    }
    T32.load(Ordering::Relaxed) == 1
}

pub(super) fn t64_ok() -> bool {
    if T64.load(Ordering::Relaxed) == 0 {
        ew64(&[1.], &[1.], false);
    }
    T64.load(Ordering::Relaxed) == 1
}

/// `Σ a[i]` — partiels ≤256 sommés par l'hôte (déterministe).
fn red<T: Copy>(dv: &CuDev, name: &str, a: &[u8], n: usize, es: usize) -> Option<Vec<T>> {
    let np = n.min(256);
    let chunk = ((n + np - 1) / np) as u64;
    let (n64, ch) = (n as u64, chunk);
    let v = cud::run(
        dv, name, &[a], np * es,
        &[
            &n64 as *const u64 as *const c_void,
            &ch as *const u64 as *const c_void,
        ],
        np,
    )?;
    Some(unbytes::<T>(&v))
}

pub fn red32(a: &[f32]) -> Option<f32> {
    let dv = cud::dv()?;
    if a.is_empty() || !t32_ok() {
        return None;
    }
    let np = a.len().min(256);
    red::<f32>(dv, "jv_sum", bytes(a), a.len(), 4)
        .map(|p| p[..np].iter().sum())
}

pub fn red64(a: &[f64]) -> Option<f64> {
    let dv = cud::dv()?;
    if a.is_empty() || !t64_ok() {
        return None;
    }
    let np = a.len().min(256);
    red::<f64>(dv, "jv_sumd", bytes(a), a.len(), 8)
        .map(|p| p[..np].iter().sum())
}
