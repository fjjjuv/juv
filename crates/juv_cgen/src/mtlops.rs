//! Dispatch Metal typé — mêmes contrats que `clops` : `None` =
//! le caller retombe CPU, et **auto-validation au 1er appel**
//! (le résultat réel est vérifié contre la référence ; échec →
//! backend marqué mort pour le processus). Réutilise les helpers
//! génériques de `clh` (bytes/unbytes/gate).

use super::clh::{bytes, gate, unbytes};
use super::mtld::{self, MtlDev};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static DEV: OnceLock<Option<MtlDev>> = OnceLock::new();
static T32: AtomicU8 = AtomicU8::new(0);
static T64: AtomicU8 = AtomicU8::new(0);
static TI: AtomicU8 = AtomicU8::new(0);

fn dev() -> Option<&'static MtlDev> {
    DEV.get_or_init(mtld::init).as_ref()
}

pub fn probe() -> bool {
    dev().is_some()
}

pub fn device_name() -> Option<String> {
    dev().map(|d| d.d.name.clone())
}

/// `a[i] OP b[i]` — relais typé vers `mtld::run1`.
fn ew(
    dv: &MtlDev,
    lib: usize,
    name: &str,
    a: &[u8],
    b: &[u8],
    n: usize,
) -> Option<Vec<u8>> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let nu = n as u32;
    mtld::run1(
        dv,
        lib,
        name,
        &[a, b],
        a.len(),
        &[(4, &nu as *const u32 as *const c_void)],
        n.max(1),
    )
}

/// Vérif unitaire pour `gate` : `ew(a,b)` == `want` sur `lib32`.
fn ew_chk<T: Copy + PartialEq>(
    dv: &MtlDev,
    a: &[T],
    b: &[T],
    want: &[T],
    name: &str,
) -> bool {
    ew(dv, dv.lib32, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<T>(&v) == want)
        .unwrap_or(false)
}

/// `a[i]+/×b[i]` f32 — auto-validé au 1er appel.
pub fn ew32(a: &[f32], b: &[f32], mul: bool) -> Option<Vec<f32>> {
    let dv = dev()?;
    if !gate(&T32, || [
        ew_chk::<f32>(dv, &[1., 2., 3.], &[4., 5., 6.], &[5., 7., 9.], "jv_add"),
        ew_chk::<f32>(dv, &[1.5, -2.], &[2., 3.], &[3., -6.], "jv_mul"),
    ]) {
        return None;
    }
    let name = if mul { "jv_mul" } else { "jv_add" };
    ew(dv, dv.lib32, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<f32>(&v))
}

/// `a[i]+/×b[i]` i32 (kernels `jv_addi`/`jv_muli`).
pub fn ewi(a: &[i32], b: &[i32], mul: bool) -> Option<Vec<i32>> {
    let dv = dev()?;
    if !gate(&TI, || [
        ew_chk::<i32>(dv, &[1, 2, 3], &[4, 5, 6], &[5, 7, 9], "jv_addi"),
        ew_chk::<i32>(dv, &[3, -2], &[2, 5], &[6, -10], "jv_muli"),
    ]) {
        return None;
    }
    let name = if mul { "jv_muli" } else { "jv_addi" };
    ew(dv, dv.lib32, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<i32>(&v))
}

/// `a[i]+/×b[i]` f64 — corps interne (entrée publique =
/// `mtlops2::ew64` qui vérifie `lib64`).
pub(super) fn ew64_t(
    dv: &MtlDev,
    a: &[f64],
    b: &[f64],
    mul: bool,
) -> Option<Vec<f64>> {
    if T64.load(Ordering::Relaxed) == 0 {
        let add = ew(dv, dv.lib64, "jv_add", bytes(&[1., 2., 3.]), bytes(&[4., 5., 6.]), 3)
            .map(|v| unbytes::<f64>(&v) == vec![5., 7., 9.])
            .unwrap_or(false);
        T64.store(if add { 1 } else { 2 }, Ordering::Relaxed);
    }
    if T64.load(Ordering::Relaxed) != 1 {
        return None;
    }
    let name = if mul { "jv_mul" } else { "jv_add" };
    ew(dv, dv.lib64, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<f64>(&v))
}

/// Relais `mtld::run1` pour `mtlops2` (réductions/matmul).
pub(super) fn raw_run(
    dv: &MtlDev,
    lib: usize,
    name: &str,
    ins: &[&[u8]],
    osize: usize,
    extra: &[(usize, *const c_void)],
    nthr: usize,
) -> Option<Vec<u8>> {
    mtld::run1(dv, lib, name, ins, osize, extra, nthr)
}

/// Helpers partagés avec `mtlops2`.
pub(super) fn dv() -> Option<&'static MtlDev> {
    dev()
}

pub(super) fn t32_ok() -> bool {
    if T32.load(Ordering::Relaxed) == 0 {
        ew32(&[1.], &[1.], false); // arme l'auto-validation
    }
    T32.load(Ordering::Relaxed) == 1
}

pub(super) fn t64_ok() -> bool {
    T64.load(Ordering::Relaxed) == 1
}
