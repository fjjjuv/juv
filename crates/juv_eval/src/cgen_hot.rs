//! Hot re-crystal (I-7 cont.): scoped watcher launched by
//! `run_module_at` (armed by `juv run`). A fn crossing `hot()`
//! during THIS run (`record_proof` → `HOTPEND`) is compiled in
//! the background — `native_sig` sees it at the next call.
//! Each generation writes a NEW dll (`*_hN.cg.dll`) — Windows
//! locks a loaded dll, the same file can't be rewritten.

use juv_gsp::Graph;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

static DONE: AtomicBool = AtomicBool::new(false);
static GEN: AtomicU64 = AtomicU64::new(0);
static LIBP: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Armed by `juv run` before eval when crystallization is
/// possible (`.gspdb` present): the file's dll path.
pub fn arm(libp: PathBuf) {
    DONE.store(false, Ordering::Relaxed);
    *LIBP.lock().unwrap() = Some(libp);
}

/// End of eval → the watcher exits its loop (joined at the
/// du `thread::scope` de `run_module_at`).
pub fn stop() {
    DONE.store(true, Ordering::Relaxed);
}

/// `true` if the watcher has potential work (armed + not done).
pub fn armed() -> bool {
    !DONE.load(Ordering::Relaxed) && LIBP.lock().unwrap().is_some()
}

/// Watcher loop: periodic wake-up; fns that became
/// hot trigger a crystal regeneration. `g` is the
/// program graph (read-only, shared with eval).
pub fn watch(g: &Graph) {
    while !DONE.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(20));
        let pend = crate::traces::take_hotpend();
        if pend.is_empty() {
            continue;
        }
        let Some(libp) = LIBP.lock().unwrap().clone() else {
            return;
        };
        let gen = GEN.fetch_add(1, Ordering::Relaxed) + 1;
        let n = crate::cgen::crystal_codegen(
            g,
            g.root.unwrap_or_default(),
            &gen_path(&libp, gen),
        );
        if n > 0 {
            eprintln!("{}", juv_rt::terr!("[hot recrystal → {n} fns compiled to C]", "[recristal à chaud → {n} fn compilées en C]"));
        }
    }
}

/// `f.cg.dll` → `f.cg_hN.dll` — a loaded dll can't be
/// rewritten on Windows: each generation gets its own file.
fn gen_path(libp: &Path, gen: u64) -> PathBuf {
    libp.with_file_name(format!(
        "{}_h{}.{}",
        libp.file_stem().unwrap_or_default().to_string_lossy(),
        gen,
        libp.extension().unwrap_or_default().to_string_lossy()
    ))
}

// ---------- Auto-crystal (sans `.gspdb` préalable) ----------
//
// `juv run` arme watcher + preuves par défaut : les sigs vues
// ce run remplissent `LEARNED` (`.gspdb` runtime), fusionnées à
// `crystal_map()` au codegen ; la fn compilée est `adopt`ée
// dans `CRYSTAL` → `crystal_known` → dispatch natif + deopt.

static LEARNED: Mutex<BTreeMap<String, BTreeSet<String>>> = Mutex::new(BTreeMap::new());
/// Décidées non-compilables (poly vues ou refus `emit_fn`) →
/// fin d'apprentissage, borne le coût par appel.
static DEAD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// `JUV_CRYSTAL_AUTO` — actif par défaut (`0`/`false`/`off`
/// ou `--no-crystal` pour couper).
pub fn auto_enabled() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| {
        !matches!(std::env::var("JUV_CRYSTAL_AUTO").ok().as_deref(), Some("0" | "false" | "off"))
    })
}

/// Hook d'appel VM (`vmt`) : sig construite seulement si ça
/// vaut le coup (pas native, pas décidée) → apprend + compte.
#[inline]
pub fn learn_call(name: &str, args: &[crate::value::Value]) {
    if !crate::traces::proofs_on()
        || juv_cgen::native_sig(name).is_some()
        || DEAD.lock().unwrap().contains(name)
    {
        return;
    }
    let sig =
        args.iter().map(crate::eval_stmt::sig_name).collect::<Vec<_>>().join(",");
    learn_sig(name, &sig);
    crate::traces::record_proof(name, &sig);
}

/// Apprend `sig` (enveloppe : déjà construite) — poly vue →
/// décidée non-compilable (`DEAD`).
#[inline]
pub fn learn_sig(name: &str, sig: &str) {
    if !crate::traces::proofs_on() || DEAD.lock().unwrap().contains(name) {
        return;
    }
    let mut g = LEARNED.lock().unwrap();
    let s = g.entry(name.to_string()).or_default();
    // Poly vue OU sig non-parsable (jamais compilable) → `DEAD`.
    if s.insert(sig.to_string()) && (s.len() > 1 || juv_cgen::parse_sig(sig).is_none()) {
        drop(g);
        DEAD.lock().unwrap().insert(name.to_string());
    }
}

/// Copie fn → sigs apprises ce run — fusionnée à `crystal_map()`.
pub fn learned_map() -> BTreeMap<String, BTreeSet<String>> {
    LEARNED.lock().unwrap().clone()
}

/// Marque décidée-non-compilable (refus `emit_fn` au codegen).
pub fn mark_dead<'a>(names: impl Iterator<Item = &'a String>) {
    DEAD.lock().unwrap().extend(names.cloned());
}

/// Post-compile : fns émises → `CRYSTAL` (`crystal_known` →
/// dispatch natif + deopt gate actifs).
pub fn adopt_all(crystal: &BTreeMap<String, BTreeSet<String>>, alive: &BTreeSet<String>) {
    let mut m = crate::traces::crystal_map();
    for n in alive {
        if let Some(s) = crystal.get(n).filter(|s| s.len() == 1) {
            m.entry(n.clone()).or_default().insert(s.iter().next().unwrap().clone());
        }
    }
    if !m.is_empty() {
        crate::traces::set_crystal(m);
    }
}
