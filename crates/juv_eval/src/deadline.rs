//! Deadline coopérative pour `timeout(f, ms)` (DX.2) —
//! un compte-à-rebours global (µs depuis le lancement) vérifié
//! à chaque `call_fn` et à chaque itération de boucle. Zéro
//! préemption brutale : la fonction s'arrête au prochain point
//! de contrôle avec une erreur `délai dépassé`.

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

/// Arme la deadline dans `ms` millisecondes → ancienne valeur
/// (0 = inactive) pour restauration par le caller.
pub fn arm(ms: u64) -> u64 {
    DEADLINE.swap(now_us() + ms * 1000, Relaxed)
}

/// Restaure une valeur précédemment lue (`arm` la retourne).
pub fn restore(prev: u64) {
    DEADLINE.store(prev, Relaxed);
}

/// `true` si une deadline est armée et dépassée.
pub fn hit() -> bool {
    let d = DEADLINE.load(Relaxed);
    d != 0 && now_us() >= d
}
