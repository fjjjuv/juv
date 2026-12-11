//! Typed OpenCL dispatch — same contracts as `gpu.rs`: `None`
//! = caller falls back to CPU, and **self-validation on 1st call**
//! (real result checked against the reference; failure → backend
//! marked dead for the process). Helpers in `clh`.

use super::cld::{self, ClDev};
use super::clh::{bytes, ew, ew_chk, gate, unbytes};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static DEV: OnceLock<Option<ClDev>> = OnceLock::new();
static T32: AtomicU8 = AtomicU8::new(0);
static T64: AtomicU8 = AtomicU8::new(0);
static TI: AtomicU8 = AtomicU8::new(0);

fn dev() -> Option<&'static ClDev> {
    DEV.get_or_init(cld::init).as_ref()
}

pub fn probe() -> bool {
    dev().is_some()
}

pub fn device_name() -> Option<String> {
    dev().map(|d| d.d.name.clone())
}

/// `a[i]+/×b[i]` f32 — self-validated (GeForce 210: real thread).
pub fn ew32(a: &[f32], b: &[f32], mul: bool) -> Option<Vec<f32>> {
    let dv = dev()?;
    if !gate(&T32, || [
        ew_chk::<f32>(dv, &[1., 2., 3.], &[4., 5., 6.], &[5., 7., 9.], "jv_add"),
        ew_chk::<f32>(dv, &[1.5, -2.], &[2., 3.], &[3., -6.], "jv_mul"),
    ]) {
        return None;
    }
    let name = if mul { "jv_mul" } else { "jv_add" };
    ew(dv, dv.prog32, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<f32>(&v))
}

/// `a[i]+/×b[i]` i32 (`jv_addi`/`jv_muli` kernels).
pub fn ewi(a: &[i32], b: &[i32], mul: bool) -> Option<Vec<i32>> {
    let dv = dev()?;
    if !gate(&TI, || [
        ew_chk::<i32>(dv, &[1, 2, 3], &[4, 5, 6], &[5, 7, 9], "jv_addi"),
        ew_chk::<i32>(dv, &[3, -2], &[2, 5], &[6, -10], "jv_muli"),
    ]) {
        return None;
    }
    let name = if mul { "jv_muli" } else { "jv_addi" };
    ew(dv, dv.prog32, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<i32>(&v))
}

/// `a[i]+/×b[i]` f64 — internal body (public entry =
/// `clops2::ew64` which checks `prog64`).
pub(super) fn ew64_t(
    dv: &ClDev,
    a: &[f64],
    b: &[f64],
    mul: bool,
) -> Option<Vec<f64>> {
    if T64.load(Ordering::Relaxed) == 0 {
        let add = ew(dv, dv.prog64, "jv_add", bytes(&[1., 2., 3.]), bytes(&[4., 5., 6.]), 3)
            .map(|v| unbytes::<f64>(&v) == vec![5., 7., 9.])
            .unwrap_or(false);
        T64.store(if add { 1 } else { 2 }, Ordering::Relaxed);
    }
    if T64.load(Ordering::Relaxed) != 1 {
        return None;
    }
    let name = if mul { "jv_mul" } else { "jv_add" };
    ew(dv, dv.prog64, name, bytes(a), bytes(b), a.len())
        .map(|v| unbytes::<f64>(&v))
}

/// Helpers shared with `clops2` (reductions/matmul).
pub(super) fn dv() -> Option<&'static ClDev> {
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
