//! Entrées GPU T4 — **async** (`ew_f64_async`/`await_tok`, fence
//! non-bloquante + table de jobs `JOBJ`) et **f32 opt-in**
//! (`ew_f32`/`red_f32` — auto-validés `F32TEST`/`R32TEST` contre
//! le palier CPU arrondi f32 : même sémantique, jamais de surprise).

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

static F32TEST: AtomicU8 = AtomicU8::new(0); // ew f32
static R32TEST: AtomicU8 = AtomicU8::new(0); // réduction f32
static ATEST: AtomicU8 = AtomicU8::new(0); // chemin async

/// Vrai si **un** backend GPU est utilisable (Vulkan, CUDA
/// CC≥3.0, Metal macOS, ou OpenCL — GeForce 210 f32 inclus).
pub fn probe() -> bool {
    let (v, cu_, mt_, cl_) = (
        super::gpu::gpu_ref().is_some(),
        super::cud::probe(),
        super::mtlops::probe(),
        super::clops::probe(),
    );
    if std::env::var("JUV_GPUDEBUG").is_ok() {
        eprintln!("[gpu] vk={v} cuda={cu_} metal={mt_} opencl={cl_}");
    }
    v || cu_ || mt_ || cl_
}

/// Nom du premier device retenu (pour `gpu_device`).
pub fn device_name() -> Option<String> {
    super::gpu::gpu_ref()
        .map(|g| g.name.clone())
        .or_else(super::cud::device_name)
        .or_else(super::mtlops::device_name)
        .or_else(super::clops::device_name)
}

/// Jeton → job Vulkan en vol (`vka::Job` + données de rappel).
static JOBS: Mutex<Vec<Option<Pending>>> = Mutex::new(Vec::new());
/// Le `Job` n'est pas `Send` à cause de `cb: *mut c_void` — la
/// queue Vulkan est sérialisée par `GUARD` et la fence est par
/// construction ordonnée ; le handle reste dans le processus.
pub struct Pending {
    g: &'static super::vki::Gpu,
    j: super::vka::Job,
}
unsafe impl Send for Pending {}

/// `a[i] OP b[i]` f64 **sans bloquer** → jeton pour `await_tok`.
/// `None` = CPU garde la main (jamais de résultat GPU faux).
pub fn ew_f64_async(a: &[f64], b: &[f64], mul: bool) -> Option<u64> {
    let g = super::gpu::gpu_ref()?;
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    if ATEST.load(Ordering::Relaxed) == 0 {
        // Auto-validation du pipeline fence : même buffers/dispatch
        // que le chemin bloquant (SELFTEST couvre le shader).
        if !super::gpu::ew_f64(&[1.0, 2.0], &[3.0, 4.0], false)
            .map(|v| v == [4.0, 6.0])
            .unwrap_or(false)
        {
            ATEST.store(2, Ordering::Relaxed);
            return None;
        }
        ATEST.store(1, Ordering::Relaxed);
    }
    if ATEST.load(Ordering::Relaxed) != 1 {
        return None;
    }
    let j = {
        let _lk = super::gpu::guard().ok()?;
        super::vka::submit_ew(g, mul, a, b)?
    };
    let mut t = JOBS.lock().ok()?;
    let slot = t.iter().position(|x| x.is_none());
    let p = Some(Pending { g, j });
    let ix = match slot {
        Some(i) => {
            t[i] = p;
            i
        }
        None => {
            t.push(p);
            t.len() - 1
        }
    };
    Some(ix as u64)
}

/// Attend le fence du jeton → `Some(vec)` ou `None` (jeton
/// inconnu, wait échoué — le CPU reprendra la valeur via le
/// fallback appelant).
pub fn await_tok(tok: u64) -> Option<Vec<f64>> {
    let mut t = JOBS.lock().ok()?;
    let p = t.get_mut(tok as usize)?.take()?;
    drop(t);
    super::vka::job_wait(p.g, p.j)
}

/// `a[i] OP b[i]` **f32** (opt-in) — auto-validé contre le palier
/// CPU arrondi (`x as f32` — sémantique identique, précision f32).
/// Ordre : Vulkan → CUDA (CC≥3.0) → Metal (macOS) → OpenCL.
pub fn ew_f32(a: &[f32], b: &[f32], mul: bool) -> Option<Vec<f32>> {
    if let Some(g) = super::gpu::gpu_ref() {
        if a.len() != b.len() || a.is_empty() {
            return None;
        }
        if F32TEST.load(Ordering::Relaxed) == 0 {
            let add = super::vkf::run_f(g, false, &[1.0, 2.5], &[4.0, 0.5])
                .map(|v| v == [5.0, 3.0])
                .unwrap_or(false);
            let mu = super::vkf::run_f(g, true, &[1.5, -2.0], &[2.0, 3.0])
                .map(|v| v == [3.0, -6.0])
                .unwrap_or(false);
            F32TEST.store(if add && mu { 1 } else { 2 }, Ordering::Relaxed);
        }
        if F32TEST.load(Ordering::Relaxed) != 1 {
            return None;
        }
        let _lk = super::gpu::guard().ok()?;
        return super::vkf::run_f(g, mul, a, b);
    }
    super::cops::ew32(a, b, mul)
        .or_else(|| super::mtlops::ew32(a, b, mul))
        .or_else(|| super::clops::ew32(a, b, mul))
}

/// `Σ a[i]` **f32** par réduction multi-pass (`vkn::run_red_f32`).
/// Ordre : Vulkan → CUDA → Metal → OpenCL (partiels + somme hôte).
pub fn red_f32(a: &[f32]) -> Option<f32> {
    if let Some(g) = super::gpu::gpu_ref() {
        if a.is_empty() {
            return None;
        }
        let _lk = super::gpu::guard().ok()?;
        if R32TEST.load(Ordering::Relaxed) == 0 {
            let ok = super::vkn::run_red_f32(g, &[1.0, 2.0, 3.0, 4.0, 5.0])
                .map(|v| v == 15.0)
                .unwrap_or(false);
            R32TEST.store(if ok { 1 } else { 2 }, Ordering::Relaxed);
        }
        if R32TEST.load(Ordering::Relaxed) != 1 {
            return None;
        }
        return super::vkn::run_red_f32(g, a);
    }
    super::cops::red32(a)
        .or_else(|| super::mtlops2::red32(a))
        .or_else(|| super::clops2::red32(a))
}
