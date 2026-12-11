//! Hot re-crystal (I-7 cont. — continuous mutation): scoped
//! watcher launched by `run_module_at` when a `.gspdb` exists.
//! A fn crossing `hot()` during THIS run (`record_proof` →
//! `HOTPEND`) is compiled in the background — `native_sig`
//! sees it at the next call (registries under Mutex). Each
//! generation writes a NEW dll (`*_hN.cg.dll`) — Windows
//! locks a loaded dll, the same file can't be rewritten.

use juv_gsp::Graph;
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
