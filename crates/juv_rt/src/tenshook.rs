//! GPU hooks for `n_*` builtins (split from `tensns.rs`
//! rule 150): `GpuFns` tuple injected by `juv_eval`,
//! `THOOK` storage, `gpu_probe`/`gpu_device` dispatch.

use crate::rt_value::RtValue;
use std::sync::RwLock;

/// f64 kernels + probes injected by `juv_eval` (Vulkan GPU via
/// `juv_cgen::gpu`) — `None` = CPU.
pub type GpuFns = (
    fn(&[f64], &[f64], bool) -> Option<Vec<f64>>, // ew
    fn() -> bool,                                  // probe
    fn() -> Option<String>,                        // device
    fn(&[f64], usize, usize, &[f64], usize) -> Option<Vec<f64>>, // mm
    fn(&[f64]) -> Option<f64>,                     // red (Σ multi-pass)
    fn(&[i32], &[i32], bool) -> Option<Vec<i32>>,  // ew i32
    fn(&[f32], &[f32], bool) -> Option<Vec<f32>>,  // ew f32 (opt-in)
    fn(&[f32]) -> Option<f32>,                     // red f32
    fn(&[f64], &[f64], bool) -> Option<u64>,       // ew async → jeton
    fn(u64) -> Option<Vec<f64>>,                   // await jeton → vec
);
static THOOK: RwLock<Option<GpuFns>> = RwLock::new(None);

pub const GPU_FNS: &[&str] = &["gpu_probe", "gpu_device"];

pub fn set_thook(fns: GpuFns) {
    *THOOK.write().unwrap() = Some(fns);
}
/// All hooks (for `tensg` — the fn pointers are `Copy`).
pub(crate) fn hooks() -> Option<GpuFns> {
    *THOOK.read().unwrap()
}

pub fn call_gpu(name: &str, _args: &[RtValue]) -> Result<RtValue, String> {
    let hk = THOOK.read().unwrap();
    match (name, hk.as_ref()) {
        ("gpu_probe", Some(f)) => Ok(RtValue::Bool(f.1())),
        ("gpu_device", Some(f)) => Ok(match f.2() {
            Some(d) => RtValue::Str(d.into()),
            None => RtValue::None,
        }),
        _ => Ok(match name {
            "gpu_probe" => RtValue::Bool(false),
            _ => RtValue::None,
        }),
    }
}
