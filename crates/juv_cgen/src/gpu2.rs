//! GPU T4 entries — **async** (`ew_f64_async`/`await_tok`,
//! non-blocking fence + `JOBJ` job table) and **opt-in f32**
//! (`ew_f32`/`red_f32` — self-validated `F32TEST`/`R32TEST` against
//! the f32-rounded CPU stage: same semantics, never a surprise).

use super::gpupick::pick;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

static F32TEST: AtomicU8 = AtomicU8::new(0); // ew f32
static R32TEST: AtomicU8 = AtomicU8::new(0); // f32 reduction
static ATEST: AtomicU8 = AtomicU8::new(0); // chemin async

/// Token → in-flight Vulkan job (`vka::Job` + callback data).
static JOBS: Mutex<Vec<Option<Pending>>> = Mutex::new(Vec::new());
/// The `Job` is not `Send` because of `cb: *mut c_void` — the
/// Vulkan queue is serialized by `GUARD` and the fence is
/// ordered by construction; the handle stays in the process.
pub struct Pending {
    g: &'static super::vki::Gpu,
    j: super::vka::Job,
}
unsafe impl Send for Pending {}

/// `a[i] OP b[i]` f64 **without blocking** → token for `await_tok`.
/// `None` = CPU keeps the hand (never a wrong GPU result).
pub fn ew_f64_async(a: &[f64], b: &[f64], mul: bool) -> Option<u64> {
    let g = super::gpu::gpu_ref()?;
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    if ATEST.load(Ordering::Relaxed) == 0 {
        // Fence pipeline self-validation: same buffers/dispatch
        // as the blocking path (SELFTEST covers the shader).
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

/// Waits for the token's fence → `Some(vec)` or `None` (unknown
/// token, failed wait — the CPU will recompute the value via the
/// fallback appelant).
pub fn await_tok(tok: u64) -> Option<Vec<f64>> {
    let mut t = JOBS.lock().ok()?;
    let p = t.get_mut(tok as usize)?.take()?;
    drop(t);
    super::vka::job_wait(p.g, p.j)
}

/// `a[i] OP b[i]` **f32** (opt-in) — self-validated against the
/// rounded CPU stage (`x as f32` — identical semantics, f32 precision).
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
    pick("cuda", || super::cops::ew32(a, b, mul))
        .or_else(|| pick("metal", || super::mtlops::ew32(a, b, mul)))
        .or_else(|| pick("opencl", || super::clops::ew32(a, b, mul)))
}

/// `Σ a[i]` **f32** by multi-pass reduction (`vkn::run_red_f32`).
/// Order: Vulkan → CUDA → Metal → OpenCL (partials + host sum).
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
    pick("cuda", || super::cops::red32(a))
        .or_else(|| pick("metal", || super::mtlops2::red32(a)))
        .or_else(|| pick("opencl", || super::clops2::red32(a)))
}
