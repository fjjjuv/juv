//! Palier GPU : `vki::init` une fois (`OnceLock`), file sérialisée
//! (`vkQueueSubmit` exige la synchro externe), et surtout
//! **auto-validation au premier dispatch** — le premier calcul
//! réel est vérifié contre la référence CPU. Échec → GPU
//! désactivé pour le processus : jamais de mauvais résultat.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

static GPU: OnceLock<Option<super::vki::Gpu>> = OnceLock::new();
static GUARD: Mutex<()> = Mutex::new(());
static SELFTEST: AtomicU8 = AtomicU8::new(0); // 0=à tester, 1=bon, 2=mort
static MMTEST: AtomicU8 = AtomicU8::new(0); // idem, shader matmul
static RDTEST: AtomicU8 = AtomicU8::new(0); // idem, réduction multi-pass
static I32TEST: AtomicU8 = AtomicU8::new(0); // idem, shader ew i32

fn gpu() -> Option<&'static super::vki::Gpu> {
    GPU.get_or_init(|| super::vki::init()).as_ref()
}

/// Accès partagé pour `gpu2` (async/f32).
pub(super) fn gpu_ref() -> Option<&'static super::vki::Gpu> {
    gpu()
}

/// La queue Vulkan exige la synchro externe — le garde sérialise
/// les submits (et seulement eux : l'attente fence est libre).
pub(super) fn guard() -> Result<std::sync::MutexGuard<'static, ()>, ()> {
    GUARD.lock().map_err(|_| ())
}

/// Vrai si **un** backend GPU est utilisable (Vulkan, CUDA
/// CC≥3.0, ou OpenCL — GeForce 210 f32 inclus).
pub fn probe() -> bool {
    let (v, cu_, cl_) =
        (gpu().is_some(), super::cud::probe(), super::clops::probe());
    if std::env::var("JUV_GPUDEBUG").is_ok() {
        eprintln!("[gpu] vk={v} cuda={cu_} opencl={cl_}");
    }
    v || cu_ || cl_
}

/// Nom du premier device retenu (pour `gpu_device`).
pub fn device_name() -> Option<String> {
    gpu()
        .map(|g| g.name.clone())
        .or_else(super::cud::device_name)
        .or_else(super::clops::device_name)
}

/// `a[i] OP b[i]` élément par élément f64 sur GPU ; `None` = CPU.
/// Ne renvoie `Some` que si la validation initiale a réussi.
/// Ordre : Vulkan → CUDA (CC≥3.0) → OpenCL (cl_khr_fp64).
pub fn ew_f64(a: &[f64], b: &[f64], mul: bool) -> Option<Vec<f64>> {
    if let Some(g) = gpu() {
        if a.len() != b.len() || a.is_empty() {
            return None;
        }
        let _lk = GUARD.lock().ok()?;
        if SELFTEST.load(Ordering::Relaxed) == 0 {
            let add = super::vkc::run(g, false, &[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0])
                .map(|v| v == [5.0, 7.0, 9.0])
                .unwrap_or(false);
            let mu = super::vkc::run(g, true, &[1.5, -2.0], &[2.0, 3.0])
                .map(|v| v == [3.0, -6.0])
                .unwrap_or(false);
            SELFTEST.store(if add && mu { 1 } else { 2 }, Ordering::Relaxed);
        }
        if SELFTEST.load(Ordering::Relaxed) != 1 {
            return None;
        }
        // Device-local présent → staging + copies (rentable sur GPU
        // discret) ; mémoire unifiée → chemin direct (optimal déjà).
        if super::vks::has_dl(g) {
            return super::vks::run_st(g, mul, a, b);
        }
        return super::vkc::run(g, mul, a, b);
    }
    super::cops::ew64(a, b, mul)
        .or_else(|| super::clops2::ew64(a, b, mul))
}

/// Matmul `a`(m·k) × `b`(k·n) → `m·n` f64 sur GPU ; `None` = CPU.
/// Même garde : auto-validation du shader matmul au 1er dispatch.
/// Ordre : Vulkan → CUDA → OpenCL (cl_khr_fp64).
pub fn dot_f64(a: &[f64], m: usize, k: usize, b: &[f64], n: usize) -> Option<Vec<f64>> {
    if let Some(g) = gpu() {
        if a.len() != m * k || b.len() != k * n || m * n == 0 {
            return None;
        }
        let _lk = GUARD.lock().ok()?;
        if MMTEST.load(Ordering::Relaxed) == 0 {
            let ok = super::vkm::run_mm(g, &[1.0, 2.0, 3.0, 4.0], 2, 2, &[5.0, 6.0, 7.0, 8.0], 2)
                .map(|v| v == [19.0, 22.0, 43.0, 50.0])
                .unwrap_or(false);
            MMTEST.store(if ok { 1 } else { 2 }, Ordering::Relaxed);
        }
        if MMTEST.load(Ordering::Relaxed) != 1 {
            return None;
        }
        return super::vkm::run_mm(g, a, m, k, b, n);
    }
    super::cops2::dot64(a, m, k, b, n)
        .or_else(|| super::clops2::dot64(a, m, k, b, n))
}

/// `Σ a[i]` f64 par **réduction multi-pass** GPU (arbre ping-pong,
/// `vkn::run_red`) ; `None` = CPU. Même garde : auto-validation
/// du pipeline réduction au premier dispatch.
pub fn red_f64(a: &[f64]) -> Option<f64> {
    if let Some(g) = gpu() {
        if a.is_empty() {
            return None;
        }
        let _lk = GUARD.lock().ok()?;
        if RDTEST.load(Ordering::Relaxed) == 0 {
            let ok = super::vkn::run_red(g, &[1.0, 2.0, 3.0, 4.0, 5.0])
                .map(|v| v == 15.0)
                .unwrap_or(false);
            RDTEST.store(if ok { 1 } else { 2 }, Ordering::Relaxed);
        }
        if RDTEST.load(Ordering::Relaxed) != 1 {
            return None;
        }
        return super::vkn::run_red(g, a);
    }
    super::cops::red64(a)
        .or_else(|| super::clops2::red64(a))
}

/// `a[i] OP b[i]` **i32** sur GPU (`spv::shader_i` — fil natif
/// entier, zéro `Float64`) ; `None` = CPU. Auto-validation i32
/// au premier dispatch, indépendante de la f64.
pub fn ew_i32(a: &[i32], b: &[i32], mul: bool) -> Option<Vec<i32>> {
    if let Some(g) = gpu() {
        if a.len() != b.len() || a.is_empty() {
            return None;
        }
        let _lk = GUARD.lock().ok()?;
        if I32TEST.load(Ordering::Relaxed) == 0 {
            let add = super::vki32::run_i(g, false, &[1, 2, 3], &[4, 5, 6])
                .map(|v| v == [5, 7, 9])
                .unwrap_or(false);
            let mu = super::vki32::run_i(g, true, &[3, -2], &[2, 5])
                .map(|v| v == [6, -10])
                .unwrap_or(false);
            I32TEST.store(if add && mu { 1 } else { 2 }, Ordering::Relaxed);
        }
        if I32TEST.load(Ordering::Relaxed) != 1 {
            return None;
        }
        return super::vki32::run_i(g, mul, a, b);
    }
    super::cops::ewi(a, b, mul)
        .or_else(|| super::clops::ewi(a, b, mul))
}
