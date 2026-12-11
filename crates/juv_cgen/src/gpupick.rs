//! `JUV_GPU` — manual GPU backend forcing. Absent → auto
//! (Vulkan→CUDA→Metal→OpenCL chain, first available per dtype).
//! `off`/`none`/`0` disables all GPU; a comma or space
//! list (`JUV_GPU=cuda,opencl`) only allows those backends —
//! the auto preference order is kept between them. Value
//! unknown → stderr warning + full auto (never a
//! GPU cut by a typo). Read once.

use std::sync::OnceLock;

const NAMES: &[&str] = &["vulkan", "cuda", "metal", "opencl"];

static ALLOWED: OnceLock<Option<Vec<&'static str>>> = OnceLock::new();

/// `None` = auto (all allowed); `Some(list)` = whitelist.
fn allowed() -> &'static Option<Vec<&'static str>> {
    ALLOWED.get_or_init(|| {
        let Ok(v) = std::env::var("JUV_GPU") else {
            return None;
        };
        if matches!(v.trim().to_ascii_lowercase().as_str(), "off" | "none" | "0") {
            return Some(Vec::new());
        }
        let mut picked: Vec<&'static str> = Vec::new();
        for s in v.split([',', ' ', ';']) {
            let s = s.trim().to_ascii_lowercase();
            if s.is_empty() {
                continue;
            }
            match NAMES.iter().copied().find(|n| *n == s) {
                Some(n) if !picked.contains(&n) => picked.push(n),
                Some(_) => {}
                None => eprintln!("{}", juv_rt::terr!("JUV_GPU: unknown backend '{s}' ({NAMES:?} or off)", "JUV_GPU : backend inconnu '{s}' ({NAMES:?} ou off)")),
            }
        }
        if picked.is_empty() {
            None // valeur invalide → auto complet
        } else {
            Some(picked)
        }
    })
}

/// `name` ∈ `NAMES` → is the backend allowed by `JUV_GPU`?
pub fn on(name: &'static str) -> bool {
    match allowed() {
        None => true,
        Some(list) => list.contains(&name),
    }
}

/// `f()` only if `name` is allowed — sugar for
/// `a().or_else(|| pick("x", b))` chains.
pub fn pick<T>(name: &'static str, f: impl FnOnce() -> Option<T>) -> Option<T> {
    if on(name) {
        f()
    } else {
        None
    }
}

/// True if **one** allowed GPU backend is usable (Vulkan,
/// CUDA CC≥3.0, Metal macOS, ou OpenCL — GeForce 210 f32
/// included). `JUV_GPU=off` → always `false`.
pub fn probe() -> bool {
    let (v, cu_, mt_, cl_) = (
        super::gpu::gpu_ref().is_some(),
        on("cuda") && super::cud::probe(),
        on("metal") && super::mtlops::probe(),
        on("opencl") && super::clops::probe(),
    );
    if std::env::var("JUV_GPUDEBUG").is_ok() {
        eprintln!("[gpu] vk={v} cuda={cu_} metal={mt_} opencl={cl_}");
    }
    v || cu_ || mt_ || cl_
}

/// Name of the first allowed device selected (for `gpu_device`).
pub fn device_name() -> Option<String> {
    super::gpu::gpu_ref()
        .map(|g| g.name.clone())
        .or_else(|| pick("cuda", super::cud::device_name))
        .or_else(|| pick("metal", super::mtlops::device_name))
        .or_else(|| pick("opencl", super::clops::device_name))
}
