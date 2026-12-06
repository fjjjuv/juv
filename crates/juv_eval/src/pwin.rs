//! I-2 — fenêtre glissante sur les preuves : les `W` derniers
//! appels par `(fn, sig)` en masque binaire (bit 1 = succès, 0 =
//! erreur, bit 0 = plus récent). Un succès ancien ne fige plus
//! le score d'extraction : une impl qui se met à échouer bascule
//! en `W` appels, pas en `W` + historique.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// `(fn, sig)` → (événements vus, masque des `W` derniers).
/// `None` = traçage off (même cycle de vie que `PROOFS`).
static PWIN: Mutex<Option<BTreeMap<(String, String), (u64, u64)>>> =
    Mutex::new(None);

/// Recyclée par `set_tracing` (None off / Some vide on).
pub(crate) fn reset(on: bool) {
    *PWIN.lock().unwrap() = if on {
        Some(BTreeMap::new())
    } else {
        None
    };
}

/// Appel `f(sig)` terminé → pousse le résultat dans l'anneau.
/// Appelé depuis `record_proof`/`record_err` (déjà gatés `PON`).
pub(crate) fn push(f: &str, sig: &str, ok: bool) {
    if let Some(m) = PWIN.lock().unwrap().as_mut() {
        let e = m
            .entry((f.to_string(), sig.to_string()))
            .or_insert((0, 0));
        e.1 = (e.1 << 1) | (ok as u64);
        e.0 = e.0.saturating_add(1);
    }
}

/// `(fn, sig)` → (n événements, masque) — `juv trace`/`run` le
/// merge dans `.gspdb` (record `PRW`, concaténé après l'ancien).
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
        // Saturer : 64 vrais chassent les 3 initiaux (faux inclus).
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
