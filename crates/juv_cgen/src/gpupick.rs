//! `JUV_GPU` — forçage manuel du backend GPU. Absent → auto
//! (chaîne Vulkan→CUDA→Metal→OpenCL, premier dispo par dtype).
//! `off`/`none`/`0` désactive tout GPU ; une liste à virgules ou
//! espaces (`JUV_GPU=cuda,opencl`) n'autorise que ces backends —
//! l'ordre de préférence auto est conservé entre eux. Valeur
//! inconnue → avertissement stderr + auto complet (jamais de
//! GPU coupé par une faute de frappe). Lu une fois.

use std::sync::OnceLock;

const NAMES: &[&str] = &["vulkan", "cuda", "metal", "opencl"];

static ALLOWED: OnceLock<Option<Vec<&'static str>>> = OnceLock::new();

/// `None` = auto (tout autorisé) ; `Some(liste)` = whitelist.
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
                None => eprintln!("JUV_GPU : backend inconnu '{s}' ({NAMES:?} ou off)"),
            }
        }
        if picked.is_empty() {
            None // valeur invalide → auto complet
        } else {
            Some(picked)
        }
    })
}

/// `name` ∈ `NAMES` → le backend est-il autorisé par `JUV_GPU` ?
pub fn on(name: &'static str) -> bool {
    match allowed() {
        None => true,
        Some(list) => list.contains(&name),
    }
}

/// `f()` seulement si `name` est autorisé — sucre pour les
/// chaînes `a().or_else(|| pick("x", b))`.
pub fn pick<T>(name: &'static str, f: impl FnOnce() -> Option<T>) -> Option<T> {
    if on(name) {
        f()
    } else {
        None
    }
}

/// Vrai si **un** backend GPU autorisé est utilisable (Vulkan,
/// CUDA CC≥3.0, Metal macOS, ou OpenCL — GeForce 210 f32
/// inclus). `JUV_GPU=off` → toujours `false`.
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

/// Nom du premier device autorisé retenu (pour `gpu_device`).
pub fn device_name() -> Option<String> {
    super::gpu::gpu_ref()
        .map(|g| g.name.clone())
        .or_else(|| pick("cuda", super::cud::device_name))
        .or_else(|| pick("metal", super::mtlops::device_name))
        .or_else(|| pick("opencl", super::clops::device_name))
}
