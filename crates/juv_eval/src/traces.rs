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
    *TRACES.lock().unwrap() = if on { Some(BTreeMap::new()) } else { None };
    *PROOFS.lock().unwrap() = if on { Some(BTreeMap::new()) } else { None };
    *ERRS.lock().unwrap() = if on { Some(BTreeMap::new()) } else { None };
    *KEV.lock().unwrap() = if on { Some(BTreeMap::new()) } else { None };
    crate::pwin::reset(on);
    PON.store(on, Ordering::Relaxed);
}

/// Traçage des signatures actif (`juv trace`) — load atomique.
#[inline]
pub fn tracing() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Comptage de preuves actif (trace OU `.gspdb` présent au `run`).
#[inline]
pub fn proofs_on() -> bool {
    PON.load(Ordering::Relaxed)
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

// ---------- Preuves accumulées (I-6) + erreurs causales (M6) ----------
//
// Actives sous `juv trace` OU `juv run` quand un `.gspdb` existe
// (les preuves ne servent que persistées — mesuré : +10 % sur le
// micro-bench fib(25) quand actives, ~0 sinon grâce à l'atomique
// `PON` testé avant tout lock). Chaque appel qui TERMINE sans
// erreur renforce la preuve « (fn, sig) tient » ; chaque appel
// qui échoue écrit une arête causale (fn, sig, genre). `juv run`
// les merge dans le `.gspdb` existant (jamais créé par `run` —
// la cristallisation reste opt-in via `juv trace`).
static PON: AtomicBool = AtomicBool::new(false);

/// Active le comptage des preuves (trace, ou run avec `.gspdb`).
pub fn set_proofs(on: bool) {
    PON.store(on, Ordering::Relaxed);
}

// Maps imbriquées `fn → (sig|kind) → n` : le chemin chaud est
// `get_mut(&str)` ×2 — ZÉRO allocation quand la clé existe (le
// coût mesuré venait des `to_string()` par appel, pas du mutex).
// Le snapshot aplatit en (fn, sig[, kind]) → n pour le GSP.
type Pf = BTreeMap<String, BTreeMap<String, u64>>;
type Ef = BTreeMap<String, BTreeMap<(String, String), u64>>;
static PROOFS: Mutex<Option<Pf>> = Mutex::new(Some(BTreeMap::new()));
static ERRS: Mutex<Option<Ef>> = Mutex::new(Some(BTreeMap::new()));
/// Coût appris I-2 : NodeId → **nanosecondes CPU EXCLUSIVES**
/// cumulées sous cette forme (le temps propre du nœud — les
/// enfants évalués sur CE thread sont soustraits via la pile
/// ci-dessous ; sous `--par`, un enfant parti sur le pool se
/// chronomètre lui-même → le total = CPU-temps toutes lanes,
/// pas wall — c'est la bonne unité pour un coût). Base de
/// l'extraction e-class.
static KEV: Mutex<Option<BTreeMap<u32, u64>>> = Mutex::new(None);

// Pile des temps fils inclusifs des évals en cours (thread-local).
std::thread_local! {
    static CHACC: std::cell::RefCell<Vec<u64>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Début de mesure pour un nœud — `None` si trace inactive
/// (hot path : un load atomique, rien d'autre).
#[inline]
pub fn cost_start() -> Option<std::time::Instant> {
    if !ACTIVE.load(Ordering::Relaxed) {
        return None;
    }
    CHACC.with(|a| a.borrow_mut().push(0));
    Some(std::time::Instant::now())
}

/// Fin de mesure : `id` a brûlé `elapsed - fils` ns propres →
/// cumul exclusif dans `KEV` ; `elapsed` remonte au parent.
#[inline]
pub fn cost_end(id: u32, t0: Option<std::time::Instant>) {
    let Some(t0) = t0 else { return };
    let incl = t0.elapsed().as_nanos() as u64;
    let sons = CHACC.with(|a| {
        let mut a = a.borrow_mut();
        let s = a.pop().unwrap_or(0);
        if let Some(p) = a.last_mut() {
            *p = p.saturating_add(incl);
        }
        s
    });
    if let Some(m) = KEV.lock().unwrap().as_mut() {
        *m.entry(id).or_insert(0) += incl.saturating_sub(sons);
    }
}

/// NodeId → ns cumulés (`juv trace` → `g.costs`).
pub fn snapshot_costs() -> BTreeMap<u32, u64> {
    KEV.lock().unwrap().clone().unwrap_or_default()
}

/// Fns dont les preuves croisent `hot()` pendant CE run — lues
/// par le watcher de re-cristal à chaud (`cgen_hot`, I-7).
static HOTPEND: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Snapshot+purge des fns devenues chaudes (watcher périodique).
pub(crate) fn take_hotpend() -> Vec<String> {
    let mut p = HOTPEND.lock().unwrap();
    std::mem::take(&mut *p).into_iter().collect()
}

/// Appel `name(sig)` terminé avec succès → la preuve se renforce.
/// Si le cumul `.gspdb`+runtime croise `hot()`, la fn devient
/// candidate au re-cristal à chaud. Hot path : un load atomique
/// `PON` ; hit path sans alloc ensuite.
#[inline]
pub fn record_proof(name: &str, sig: &str) {
    if !PON.load(Ordering::Relaxed) {
        return;
    }
    if let Some(m) = PROOFS.lock().unwrap().as_mut() {
        match m.get_mut(name).and_then(|s| s.get_mut(sig)) {
            Some(n) => *n += 1,
            None => {
                m.entry(name.to_string())
                    .or_default()
                    .insert(sig.to_string(), 1);
            }
        }
        crate::pwin::push(name, sig, true);
        // Croisement du seuil (borné : on ne teste qu'en approche).
        let n: u64 = m.get(name).map(|s| s.values().sum()).unwrap_or(0);
        if n <= crate::cgen::hot()
            && cs_proofs(name)
                .is_none_or(|b| b + n >= crate::cgen::hot())
            && juv_cgen::native_sig(name).is_none()
        {
            HOTPEND.lock().unwrap().insert(name.to_string());
        }
    }
}

/// Appel `name(sig)` terminé en erreur → arête causale `kind`.
#[inline]
pub fn record_err(name: &str, sig: &str, kind: String) {
    if !PON.load(Ordering::Relaxed) {
        return;
    }
    if let Some(m) = ERRS.lock().unwrap().as_mut() {
        match m
            .get_mut(name)
            .and_then(|s| s.get_mut(&(sig.to_string(), kind.clone())))
        {
            Some(n) => *n += 1,
            None => {
                m.entry(name.to_string())
                    .or_default()
                    .insert((sig.to_string(), kind), 1);
            }
        }
        crate::pwin::push(name, sig, false);
    }
}

/// (preuves, erreurs) observées, aplaties au schéma GSP —
/// `juv trace`/`juv run` les merge dans `.gspdb`.
pub fn snapshot_pf() -> (
    BTreeMap<(String, String), u64>,
    BTreeMap<(String, String, String), u64>,
) {
    let pf = PROOFS.lock().unwrap().clone().unwrap_or_default();
    let ef = ERRS.lock().unwrap().clone().unwrap_or_default();
    (
        pf.into_iter()
            .flat_map(|(f, s)| s.into_iter().map(move |(g, n)| ((f.clone(), g), n)))
            .collect(),
        ef.into_iter().flat_map(|(f, s)| {
            s.into_iter().map(move |((g, k), n)| ((f.clone(), g, k), n))
        }).collect(),
    )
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
    let (np, ne) = {
        let (p, e) = (PROOFS.lock().unwrap(), ERRS.lock().unwrap());
        (
            p.as_ref()
                .map(|m| m.values().flat_map(|s| s.values()).sum::<u64>())
                .unwrap_or(0),
            e.as_ref()
                .map(|m| m.values().flat_map(|s| s.values()).sum::<u64>())
                .unwrap_or(0),
        )
    };
    if np + ne > 0 {
        out.push_str(&format!(
            "{np} preuves d'appels réussis, {ne} erreurs causales\n"
        ));
    }
    let nk = KEV
        .lock()
        .unwrap()
        .as_ref()
        .map(|m| m.values().sum::<u64>())
        .unwrap_or(0);
    if nk > 0 {
        out.push_str(&format!(
            "{:.3} s CPU d'évaluations (coût appris I-2)\n",
            nk as f64 / 1e9
        ));
    }
    out
}

// ---------- Graduation des garanties (C9) ----------
//
// `juv trace` écrit `f.juvtraces` ; `juv run --crystal` le charge :
// chaque fn MONOMORPHE devient un "cristal" — un appel avec une
// signature inconnue est une erreur, pas un fallback silencieux.

static CRYSTAL: Mutex<Option<BTreeMap<String, BTreeSet<String>>>> =
    Mutex::new(None);
/// Carte cristal NON VIDE installée (atomique — les chemins
/// chauds VM ne paient `crystal_known` que si `true`).
static CRYSON: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub fn crystal_on() -> bool {
    CRYSON.load(std::sync::atomic::Ordering::Relaxed)
}

/// Copie des traces observées (pour les merger dans le GSP — M4).
pub fn snapshot() -> BTreeMap<String, BTreeSet<String>> {
    TRACES.lock().unwrap().clone().unwrap_or_default()
}

/// Alimente le mode cristal depuis une map (traces du GSP ou fichier).
pub fn set_crystal(m: BTreeMap<String, BTreeSet<String>>) {
    CRYSON.store(!m.is_empty(), std::sync::atomic::Ordering::Relaxed);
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
    CRYSON.store(!m.is_empty(), std::sync::atomic::Ordering::Relaxed);
    *CRYSTAL.lock().unwrap() = Some(m);
    Ok(())
}

pub fn clear_crystal() {
    CRYSON.store(false, std::sync::atomic::Ordering::Relaxed);
    *CRYSTAL.lock().unwrap() = None;
}

/// I-6 suite — `refondre("f")` : sort `f` du cristal → la fn repasse
/// en interprété pur, et ses futures traces re-cristalliseront au
/// prochain `juv trace`. Retourne `true` si `f` était cristallisée.
pub fn refondre(name: &str) -> bool {
    let mut g = CRYSTAL.lock().unwrap();
    let r = g.as_mut().map(|m| m.remove(name).is_some()).unwrap_or(false);
    CRYSON.store(
        g.as_ref().map(|m| !m.is_empty()).unwrap_or(false),
        std::sync::atomic::Ordering::Relaxed,
    );
    r
}

/// Copie de la carte cristal (fn → signatures) — codegen E2 l'utilise
/// pour choisir les fns monomorphes à compiler en C.
pub fn crystal_map() -> BTreeMap<String, BTreeSet<String>> {
    CRYSTAL.lock().unwrap().clone().unwrap_or_default()
}

/// Preuves du `.gspdb` chargé (fn,sig → n) — `crystal_codegen` les
/// lit pour le seuil de chaleur `HOT` (le graphe passé au codegen
/// est le graphe SOURCE, ses `proofs` sont vides).
static CSPROOFS: Mutex<Option<BTreeMap<(String, String), u64>>> =
    Mutex::new(None);

pub fn set_cs_proofs(m: BTreeMap<(String, String), u64>) {
    *CSPROOFS.lock().unwrap() = Some(m);
}

/// Preuves accumulées pendant CE run (compteur `PROOFS`) —
/// croisées avec `cs_proofs` pour le seuil de chaleur (le
/// re-cristal à chaud juge baseline + runtime, pas baseline seule).
pub(crate) fn rt_proofs(name: &str) -> u64 {
    PROOFS
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|m| m.get(name).map(|s| s.values().sum()))
        .unwrap_or(0)
}

/// `(fn, sig)` → preuves cumulées du `.gspdb`. `None` = carte
/// jamais chargée (`.gspdb` pré-I-6 sans PRF) → le seuil de
/// chaleur ne s'applique PAS (comportement historique).
pub fn cs_proofs(name: &str) -> Option<u64> {
    CSPROOFS.lock().unwrap().as_ref().map(|m| {
        m.iter()
            .filter(|((f, _), _)| f == name)
            .map(|(_, n)| *n)
            .sum()
    })
}

/// La fn a des signatures cristal connues → l'appel doit passer par
/// `frame` (check_crystal/note_deopt — la VM n'a pas de déopt).
pub fn crystal_known(name: &str) -> bool {
    CRYSTAL
        .lock()
        .unwrap()
        .as_ref()
        .map(|m| m.contains_key(name))
        .unwrap_or(false)
}

/// Vérifie un appel en mode cristal (C9 douce) : `None` = ok (fn
/// absente, polymorphe, ou signature connue) ; `Some(msg)` = fn
/// monomorphe + signature inconnue → la caller déopte vers
/// l'interpréteur au lieu de casser le programme.
pub fn check_crystal(name: &str, sig: &str, line: u32) -> Option<String> {
    let g = CRYSTAL.lock().unwrap();
    let m = g.as_ref()?;
    let sigs = m.get(name)?;
    if sigs.len() == 1 && !sigs.contains(sig) {
        let _ = line;
        return Some(format!(
            "cristal brisé — '{name}' attend [{}], reçu [{sig}]",
            sigs.iter().next().cloned().unwrap_or_default()
        ));
    }
    None
}

/// Déopt : enregistre la signature inconnue dans la carte cristal.
/// La fn devient polymorphe — plus jamais cristallisable jusqu'à
/// re-traçage (c'est la re-cristallisation C9).
pub fn note_deopt(name: &str, sig: &str) {
    if let Some(m) = CRYSTAL.lock().unwrap().as_mut() {
        m.entry(name.to_string())
            .or_default()
            .insert(sig.to_string());
    }
}
