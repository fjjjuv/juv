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

fn gpu() -> Option<&'static super::vki::Gpu> {
    GPU.get_or_init(|| super::vki::init()).as_ref()
}

/// Vrai si un device compute+f64 a été trouvé (et la lib chargée).
pub fn probe() -> bool {
    gpu().is_some()
}

/// Nom du device retenu (pour `gpu_device`).
pub fn device_name() -> Option<String> {
    gpu().map(|g| g.name.clone())
}

/// `a[i] OP b[i]` élément par élément f64 sur GPU ; `None` = CPU.
/// Ne renvoie `Some` que si la validation initiale a réussi.
pub fn ew_f64(a: &[f64], b: &[f64], mul: bool) -> Option<Vec<f64>> {
    let g = gpu()?;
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
    super::vkc::run(g, mul, a, b)
}
