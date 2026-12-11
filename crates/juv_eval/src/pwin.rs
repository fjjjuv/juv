//! I-2 — sliding window over proofs: the last `W` calls per
//! `(fn, sig)` as a bitmask (bit 1 = success, 0 = error,
//! bit 0 = most recent). An old success no longer freezes the
//! extraction score: an impl that starts failing flips in `W`
//! calls, not `W` + history.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// `(fn, sig)` → (events seen, mask of the last `W`).
/// `None` = tracing off (same lifecycle as `PROOFS`).
static PWIN: Mutex<Option<BTreeMap<(String, String), (u64, u64)>>> =
    Mutex::new(None);

/// Recycled by `set_tracing` (None off / empty Some on).
pub(crate) fn reset(on: bool) {
    *PWIN.lock().unwrap() = if on {
        Some(BTreeMap::new())
    } else {
        None
    };
}

/// Call `f(sig)` finished → pushes the result into the ring.
/// Called from `record_proof`/`record_err` (already `PON`-gated).
pub(crate) fn push(f: &str, sig: &str, ok: bool) {
    if let Some(m) = PWIN.lock().unwrap().as_mut() {
        let e = m
            .entry((f.to_string(), sig.to_string()))
            .or_insert((0, 0));
        e.1 = (e.1 << 1) | (ok as u64);
        e.0 = e.0.saturating_add(1);
    }
}

/// `(fn, sig)` → (n events, mask) — `juv trace`/`run` merges it
/// into `.gspdb` (`PRW` record, concatenated after the old one).
pub fn snapshot_pwin() -> BTreeMap<(String, String), (u64, u64)> {
    PWIN.lock().unwrap().clone().unwrap_or_default()
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn ring_keeps_last_w_outcomes() {
        reset(true);
        push("f", "int", true);
        push("f", "int", true);
        push("f", "int", false);
        let m = snapshot_pwin();
        let (n, mask) = m[&("f".into(), "int".into())];
        assert_eq!(n, 3);
        assert_eq!(mask & 0b111, 0b110); // récent=bit0 : 0,1,1
        // Saturate: 64 real ones chase the 3 initial (false included).
        for _ in 0..64 {
            push("f", "int", true);
        }
        let (n, mask) = snapshot_pwin()[&("f".into(), "int".into())];
        assert_eq!(n, 67);
        assert_eq!(mask.count_ones(), 64);
        reset(false);
        assert!(PWIN.lock().unwrap().is_none());
    }
}
