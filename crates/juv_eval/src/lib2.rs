//! Parallelism budget — global in-flight parallel task slots
//! (split from `lib.rs`, 150-line cap).

use std::sync::atomic::{AtomicUsize, Ordering};

/// Global in-flight parallel task budget (`usize::MAX` = uninitialized).
pub(crate) static PAR_BUDGET: AtomicUsize = AtomicUsize::new(usize::MAX);

/// Initializes the budget: ~2× the core count.
/// Doesn't overwrite an explicit setting (`set_par_budget` / `--seq`).
pub fn init_parallelism() {
    let n = std::thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(1);
    PAR_BUDGET
        .compare_exchange(usize::MAX, n * 2, Ordering::Relaxed, Ordering::Relaxed)
        .ok();
}

/// Forces the parallel budget (0 = fully sequential). Benchmarks.
pub fn set_par_budget(n: usize) {
    PAR_BUDGET.store(n, Ordering::Relaxed);
}

/// Tries to reserve a parallel slot. The guard returns it at the end.
pub(crate) struct ParSlot;

pub(crate) fn try_take_slot() -> Option<ParSlot> {
    loop {
        let b = PAR_BUDGET.load(Ordering::Relaxed);
        if b == 0 || b == usize::MAX {
            return None;
        }
        if PAR_BUDGET
            .compare_exchange_weak(b, b - 1, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        {
            return Some(ParSlot);
        }
    }
}

impl Drop for ParSlot {
    fn drop(&mut self) {
        PAR_BUDGET.fetch_add(1, Ordering::Relaxed);
    }
}
