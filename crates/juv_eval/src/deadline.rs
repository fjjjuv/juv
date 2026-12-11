//! Cooperative deadline for `timeout(f, ms)` (DX.2) —
//! a global countdown (µs since launch) checked
//! on each `call_fn` and each loop iteration. Zero
//! hard preemption: the function stops at the next
//! checkpoint with a `deadline exceeded` error.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

static DEADLINE: AtomicU64 = AtomicU64::new(0);

fn base() -> std::time::Instant {
    static T0: OnceLock<std::time::Instant> = OnceLock::new();
    *T0.get_or_init(std::time::Instant::now)
}

fn now_us() -> u64 {
    base().elapsed().as_micros() as u64
}

/// Arms the deadline `ms` milliseconds out → previous value
/// (0 = inactive) for restoration by the caller.
pub fn arm(ms: u64) -> u64 {
    DEADLINE.swap(now_us() + ms * 1000, Relaxed)
}

/// Restores a previously read value (`arm` returns it).
pub fn restore(prev: u64) {
    DEADLINE.store(prev, Relaxed);
}

/// `true` if a deadline is armed and exceeded.
pub fn hit() -> bool {
    let d = DEADLINE.load(Relaxed);
    d != 0 && now_us() >= d
}
