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

// ---------- Graduation des garanties (C9) ----------
//
// `juv trace` écrit `f.juvtraces` ; `juv run --crystal` le charge :
// chaque fn MONOMORPHE devient un "cristal" — un appel avec une
// signature inconnue est une erreur, pas un fallback silencieux.

static CRYSTAL: Mutex<Option<BTreeMap<String, BTreeSet<String>>>> =
    Mutex::new(None);

/// Copie des traces observées (pour les merger dans le GSP — M4).
pub fn snapshot() -> BTreeMap<String, BTreeSet<String>> {
    TRACES.lock().unwrap().clone().unwrap_or_default()
}

/// Alimente le mode cristal depuis une map (traces du GSP ou fichier).
pub fn set_crystal(m: BTreeMap<String, BTreeSet<String>>) {
    *CRYSTAL.lock().unwrap() = Some(m);
}

/// Sérialise les traces → `path` (format texte : `nom|sig1|sig2`).
pub fn save(path: &std::path::Path) -> Result<(), String> {
    let g = TRACES.lock().unwrap();
    let Some(m) = g.as_ref() else {
        return Ok(()); // rien observé → pas de fichier
    };
    let mut s = String::from("JUVTRACE1\n");
    for (name, sigs) in m {
        s.push_str(&format!("{}|{}\n", name, sigs.iter().cloned().collect::<Vec<_>>().join("|")));
    }
    std::fs::write(path, s).map_err(|e| e.to_string())
}

/// Charge un `.juvtraces` → mode cristal actif.
pub fn load_crystal(path: &std::path::Path) -> Result<(), String> {
    let src = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    if !src.starts_with("JUVTRACE1") {
        return Err("format .juvtraces inconnu".into());
    }
    let mut m = BTreeMap::new();
    for line in src.lines().skip(1) {
        if line.is_empty() {
            continue;
        }
        let mut it = line.split('|');
        let name = it.next().unwrap_or("").to_string();
        let sigs: BTreeSet<String> = it.map(|s| s.to_string()).collect();
        m.insert(name, sigs);
    }
    *CRYSTAL.lock().unwrap() = Some(m);
    Ok(())
}

pub fn clear_crystal() {
    *CRYSTAL.lock().unwrap() = None;
}

/// Copie de la carte cristal (fn → signatures) — codegen E2 l'utilise
/// pour choisir les fns monomorphes à compiler en C.
pub fn crystal_map() -> BTreeMap<String, BTreeSet<String>> {
    CRYSTAL.lock().unwrap().clone().unwrap_or_default()
}

/// Vérifie un appel en mode cristal : si `name` est monomorphe et que
/// `sig` n'est pas la signature observée → erreur de graduation.
pub fn check_crystal(name: &str, sig: &str, line: u32) -> Result<(), String> {
    let g = CRYSTAL.lock().unwrap();
    let Some(m) = g.as_ref() else {
        return Ok(());
    };
    if let Some(sigs) = m.get(name) {
        if sigs.len() == 1 && !sigs.contains(sig) {
            let _ = line;
            return Err(format!(
                "cristal brisé — '{name}' attend [{}], reçu [{sig}]",
                sigs.iter().next().cloned().unwrap_or_default()
            ));
        }
    }
    Ok(())
}
