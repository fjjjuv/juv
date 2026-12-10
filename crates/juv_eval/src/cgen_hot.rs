//! Re-cristal à chaud (I-7 suite — mutation continue) : watcher
//! scoped lancé par `run_module_at` quand un `.gspdb` existe.
//! Une fn qui croise `hot()` pendant CE run (`record_proof` →
//! `HOTPEND`) est compilée en tâche de fond — `native_sig` la
//! voit au prochain appel (registres sous Mutex). Chaque
//! génération écrit une dll NOUVELLE (`*_hN.cg.dll`) — Windows
//! verrouille une dll chargée, impossible de réécrire la même.

use juv_gsp::Graph;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

static DONE: AtomicBool = AtomicBool::new(false);
static GEN: AtomicU64 = AtomicU64::new(0);
static LIBP: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Armé par `juv run` avant l'éval quand la cristallisation est
/// possible (`.gspdb` présent) : chemin de la dll du fichier.
pub fn arm(libp: PathBuf) {
    DONE.store(false, Ordering::Relaxed);
    *LIBP.lock().unwrap() = Some(libp);
}

/// Fin de l'éval → le watcher sort de sa boucle (join à la fin
/// du `thread::scope` de `run_module_at`).
pub fn stop() {
    DONE.store(true, Ordering::Relaxed);
}

/// `true` si le watcher a du travail potentiel (armé + pas fini).
pub fn armed() -> bool {
    !DONE.load(Ordering::Relaxed) && LIBP.lock().unwrap().is_some()
}

/// Boucle du watcher : réveil périodique, les fns devenues
/// chaudes déclenchent une régénération cristal. `g` est le
/// graphe du programme (lecture seule, partagé avec l'éval).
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
            eprintln!("[recristal à chaud → {n} fn compilées en C]");
        }
    }
}

/// `f.cg.dll` → `f.cg_hN.dll` — une dll chargée ne se réécrit
/// pas sous Windows : chaque génération a son propre fichier.
fn gen_path(libp: &Path, gen: u64) -> PathBuf {
    libp.with_file_name(format!(
        "{}_h{}.{}",
        libp.file_stem().unwrap_or_default().to_string_lossy(),
        gen,
        libp.extension().unwrap_or_default().to_string_lossy()
    ))
}
