//! Traces d'exécution (I-6, M4-v0) — le registre des observations.
//!
//! Chaque appel de fonction enregistre la **signature observée** :
//! `f: int,int → int`. Accumulées dans le GSP (persisté), ces traces
//! alimentent la cristallisation : une fn vue avec UNE seule signature
//! est un candidat à la spécialisation (gazeux → cristal).
//!
//! Activé par `set_tracing(true)` (flag `--trace` / `juv trace`).
//! Thread-safe mais opt-in : aucun coût quand inactif.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// fn → signatures observées (triées pour un dump déterministe)
static TRACES: Mutex<Option<BTreeMap<String, BTreeSet<String>>>> =
    Mutex::new(None);
static ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn set_tracing(on: bool) {
    ACTIVE.store(on, Ordering::Relaxed);
    if on {
        *TRACES.lock().unwrap() = Some(BTreeMap::new());
    } else {
        *TRACES.lock().unwrap() = None;
    }
}

/// `f` appelée avec des args de types `t1, t2…` → enregistre.
/// Hot path : un load atomique avant tout lock.
#[inline]
pub fn record_call(name: &str, sig: String) {
    if !ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    if let Some(m) = TRACES.lock().unwrap().as_mut() {
        m.entry(name.to_string()).or_default().insert(sig);
    }
}

/// Rapport : fns monomorphes (1 signature) vs polymorphes —
/// les premières sont les candidates à la cristallisation.
pub fn dump() -> String {
    let g = TRACES.lock().unwrap();
    let Some(m) = g.as_ref() else {
        return "traces inactives".into();
    };
    let mut out = String::new();
    let (mut mono, mut poly) = (0, 0);
    for (name, sigs) in m {
        if sigs.len() == 1 {
            mono += 1;
        } else {
            poly += 1;
        }
        out.push_str(&format!("{name} — {} sig: {}\n", sigs.len(), sigs.iter().cloned().collect::<Vec<_>>().join(" | ")));
    }
    out.push_str(&format!(
        "{mono} monomorphes (cristallisables), {poly} polymorphes\n"
    ));
    out
}
