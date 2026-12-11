//! Execution traces (I-6, M4-v0) — the observation registry.
//!
//! Each function call records the **observed signature**:
//! `f: int,int → int`. Accumulated in the GSP (persisted), these
//! traces feed crystallization: a fn seen with ONE signature
//! is a specialization candidate (gas → crystal).
//!
//! Enabled by `set_tracing(true)` (`--trace` flag / `juv trace`).
//! Thread-safe but opt-in: zero cost when inactive.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// fn → observed signatures (sorted for a deterministic dump)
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

/// Signature tracing active (`juv trace`) — atomic load.
#[inline]
pub fn tracing() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Proof counting active (trace OR `.gspdb` present at `run`).
#[inline]
pub fn proofs_on() -> bool {
    PON.load(Ordering::Relaxed)
}

/// `f` called with args of types `t1, t2…` → record.
/// Hot path: one atomic load before any lock.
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
// Active under `juv trace` OR `juv run` when a `.gspdb` exists
// (proofs only matter persisted — measured: +10% on the
// fib(25) micro-bench when on, ~0 else thanks to the `PON`
// atomic tested before any lock). Each call that FINISHES
// without error strengthens the "(fn, sig) holds" proof; each
// failing call writes a causal edge (fn, sig, kind). `juv run`
// merges them into the existing `.gspdb` (never created by `run` —
// crystallization stays opt-in via `juv trace`).
static PON: AtomicBool = AtomicBool::new(false);

/// Enables proof counting (trace, or run with `.gspdb`).
pub fn set_proofs(on: bool) {
    PON.store(on, Ordering::Relaxed);
}

// Nested maps `fn → (sig|kind) → n`: the hot path is
// `get_mut(&str)` ×2 — ZERO allocation when the key exists (the
// measured cost came from `to_string()` per call, not the mutex).
// The snapshot flattens to (fn, sig[, kind]) → n for the GSP.
type Pf = BTreeMap<String, BTreeMap<String, u64>>;
type Ef = BTreeMap<String, BTreeMap<(String, String), u64>>;
static PROOFS: Mutex<Option<Pf>> = Mutex::new(Some(BTreeMap::new()));
static ERRS: Mutex<Option<Ef>> = Mutex::new(Some(BTreeMap::new()));
/// I-2 learned cost: NodeId → cumulative **EXCLUSIVE CPU
/// nanoseconds** under this node (the node's own time — children
/// evaluated on THIS thread are subtracted via the stack below;
/// under `--par`, a child gone to the pool times itself → total =
/// CPU-time all lanes, not wall — the right unit for a cost).
/// e-class extraction base.
static KEV: Mutex<Option<BTreeMap<u32, u64>>> = Mutex::new(None);

// Stack of inclusive child-times for in-flight evals (thread-local).
std::thread_local! {
    static CHACC: std::cell::RefCell<Vec<u64>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Measure start for a node — `None` if tracing inactive
/// (hot path : un load atomique, rien d'autre).
#[inline]
pub fn cost_start() -> Option<std::time::Instant> {
    if !ACTIVE.load(Ordering::Relaxed) {
        return None;
    }
    CHACC.with(|a| a.borrow_mut().push(0));
    Some(std::time::Instant::now())
}

/// Measure end: `id` burned `elapsed - children` own ns →
/// exclusive accumulation in `KEV`; `elapsed` goes to the parent.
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

/// Fns whose proofs crossed `hot()` during THIS run — read
/// by the hot re-crystal watcher (`cgen_hot`, I-7).
static HOTPEND: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Snapshot+purge of fns that became hot (periodic watcher).
pub(crate) fn take_hotpend() -> Vec<String> {
    let mut p = HOTPEND.lock().unwrap();
    std::mem::take(&mut *p).into_iter().collect()
}

/// Call `name(sig)` finished OK → the proof strengthens.
/// If the `.gspdb`+runtime cumul crosses `hot()`, the fn becomes
/// a hot re-crystal candidate. Hot path: one `PON` atomic
/// load; hit path without alloc afterwards.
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

/// Call `name(sig)` finished in error → causal edge `kind`.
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
/// `juv trace`/`juv run` merges them into `.gspdb`.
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
/// the first ones are crystallization candidates.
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
    out.push_str(&juv_rt::terr!(
        "{mono} monomorphic (crystallizable), {poly} polymorphic\n",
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
        out.push_str(&juv_rt::terr!(
            "{:.3} s CPU of evaluations (I-2 learned cost)\n",
            "{:.3} s CPU d'évaluations (coût appris I-2)\n",
            nk as f64 / 1e9
        ));
    }
    out
}

// ---------- Guarantees graduation (C9) ----------
//
// `juv trace` writes `f.juvtraces`; `juv run --crystal` loads it:
// each MONOMORPHIC fn becomes a "crystal" — a call with an
// unknown signature is an error, not a silent fallback.

static CRYSTAL: Mutex<Option<BTreeMap<String, BTreeSet<String>>>> =
    Mutex::new(None);
/// NON-EMPTY crystal map installed (atomic — VM hot paths
/// only pay `crystal_known` when `true`).
static CRYSON: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub fn crystal_on() -> bool {
    CRYSON.load(std::sync::atomic::Ordering::Relaxed)
}

/// Copy of observed traces (to merge into the GSP — M4).
pub fn snapshot() -> BTreeMap<String, BTreeSet<String>> {
    TRACES.lock().unwrap().clone().unwrap_or_default()
}

/// Feeds crystal mode from a map (GSP or file traces).
pub fn set_crystal(m: BTreeMap<String, BTreeSet<String>>) {
    CRYSON.store(!m.is_empty(), std::sync::atomic::Ordering::Relaxed);
    *CRYSTAL.lock().unwrap() = Some(m);
}

/// Serializes traces → `path` (text format: `name|sig1|sig2`).
pub fn save(path: &std::path::Path) -> Result<(), String> {
    let g = TRACES.lock().unwrap();
    let Some(m) = g.as_ref() else {
        return Ok(()); // nothing observed → no file
    };
    let mut s = String::from("JUVTRACE1\n");
    for (name, sigs) in m {
        s.push_str(&format!("{}|{}\n", name, sigs.iter().cloned().collect::<Vec<_>>().join("|")));
    }
    std::fs::write(path, s).map_err(|e| e.to_string())
}

/// Loads a `.juvtraces` → crystal mode active.
pub fn load_crystal(path: &std::path::Path) -> Result<(), String> {
    let src = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    if !src.starts_with("JUVTRACE1") {
        return Err(juv_rt::terr!("unknown .juvtraces format", "format .juvtraces inconnu"));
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

/// I-6 cont. — `refondre("f")`: pulls `f` out of crystal → the fn
/// en interprété pur, et ses futures traces re-cristalliseront au
/// next `juv trace`. Returns `true` if `f` was crystallized.
pub fn refondre(name: &str) -> bool {
    let mut g = CRYSTAL.lock().unwrap();
    let r = g.as_mut().map(|m| m.remove(name).is_some()).unwrap_or(false);
    CRYSON.store(
        g.as_ref().map(|m| !m.is_empty()).unwrap_or(false),
        std::sync::atomic::Ordering::Relaxed,
    );
    r
}

/// Copy of the crystal map (fn → signatures) — E2 codegen uses it
/// to pick monomorphic fns to compile to C.
pub fn crystal_map() -> BTreeMap<String, BTreeSet<String>> {
    CRYSTAL.lock().unwrap().clone().unwrap_or_default()
}

/// Proofs of the loaded `.gspdb` (fn,sig → n) — `crystal_codegen`
/// reads them for the `HOT` heat threshold (the graph passed to
/// codegen is the SOURCE graph, its `proofs` are empty).
static CSPROOFS: Mutex<Option<BTreeMap<(String, String), u64>>> =
    Mutex::new(None);

pub fn set_cs_proofs(m: BTreeMap<(String, String), u64>) {
    *CSPROOFS.lock().unwrap() = Some(m);
}

/// Proofs accumulated during THIS run (`PROOFS` counter) —
/// crossed with `cs_proofs` for the heat threshold (hot
/// re-crystal judges baseline + runtime, not baseline alone).
pub(crate) fn rt_proofs(name: &str) -> u64 {
    PROOFS
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|m| m.get(name).map(|s| s.values().sum()))
        .unwrap_or(0)
}

/// `(fn, sig)` → preuves cumulées du `.gspdb`. `None` = carte
/// never loaded (pre-I-6 `.gspdb` without PRF) → the
/// chaleur ne s'applique PAS (comportement historique).
pub fn cs_proofs(name: &str) -> Option<u64> {
    CSPROOFS.lock().unwrap().as_ref().map(|m| {
        m.iter()
            .filter(|((f, _), _)| f == name)
            .map(|(_, n)| *n)
            .sum()
    })
}

/// The fn has known crystal signatures → the call must go through
/// `frame` (check_crystal/note_deopt — the VM has no deopt).
pub fn crystal_known(name: &str) -> bool {
    CRYSTAL
        .lock()
        .unwrap()
        .as_ref()
        .map(|m| m.contains_key(name))
        .unwrap_or(false)
}

/// Checks a call in crystal mode (soft C9): `None` = ok (fn
/// absente, polymorphe, ou signature connue) ; `Some(msg)` = fn
/// monomorphic + unknown signature → the caller deopts to the
/// interpreter instead of breaking the program.
pub fn check_crystal(name: &str, sig: &str, line: u32) -> Option<String> {
    let g = CRYSTAL.lock().unwrap();
    let m = g.as_ref()?;
    let sigs = m.get(name)?;
    if sigs.len() == 1 && !sigs.contains(sig) {
        let _ = line;
        return Some(juv_rt::terr!(
            "broken crystal — '{name}' expects [{}], got [{sig}]", "cristal brisé — '{name}' attend [{}], reçu [{sig}]",
            sigs.iter().next().cloned().unwrap_or_default()
        ));
    }
    None
}

/// Deopt: records the unknown signature in the crystal map.
/// The fn becomes polymorphic — never crystallizable again until
/// re-tracing (that's C9 re-crystallization).
pub fn note_deopt(name: &str, sig: &str) {
    if let Some(m) = CRYSTAL.lock().unwrap().as_mut() {
        m.entry(name.to_string())
            .or_default()
            .insert(sig.to_string());
    }
}
