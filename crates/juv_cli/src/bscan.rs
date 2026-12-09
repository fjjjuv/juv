//! Scan du projet (M9.1) — classe les fichiers par langage
//! pour le manifeste/orchestration : `.juv`, natif C/C++/Rust,
//! JVM, UI. Rapport affiché + garde-fou de collisions.

use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct Scan {
    pub juv: Vec<PathBuf>,
    pub native: Vec<PathBuf>,
    pub jvm: Vec<PathBuf>,
    pub ui: Vec<PathBuf>,
    pub assets: Vec<PathBuf>,
}

fn class(e: &std::fs::DirEntry) -> Option<usize> {
    let ext = e.path().extension()?.to_string_lossy().to_lowercase();
    Some(match ext.as_str() {
        "juv" => 0,
        "c" | "cpp" | "cc" | "rs" | "h" | "hpp" => 1,
        "java" | "kt" | "scala" => 2,
        "html" | "css" | "js" => 3,
        "png" | "jpg" | "svg" | "ico" | "ttf" | "wav" => 4,
        _ => return None,
    })
}

fn walk(dir: &Path, depth: u32, s: &mut Scan) {
    if depth > 8 {
        return; // anti-récursion profonde / liens symboliques
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with('.') || n == "target" || n == "node_modules" {
            continue;
        }
        if p.is_dir() {
            walk(&p, depth + 1, s);
            continue;
        }
        match class(&e) {
            Some(0) => s.juv.push(p),
            Some(1) => s.native.push(p),
            Some(2) => s.jvm.push(p),
            Some(3) => s.ui.push(p),
            _ => s.assets.push(p),
        }
    }
}

/// Scanne le projet ; affiche le rapport de détection.
pub fn scan(dir: &Path) -> Scan {
    let mut s = Scan::default();
    walk(dir, 0, &mut s);
    let line = |n: &str, l: &[PathBuf]| {
        if !l.is_empty() {
            eprintln!("  {n}: {} fichier(s)", l.len());
        }
    };
    eprintln!("[scan] détection automatique :");
    line("juv", &s.juv);
    line("natif (c/cpp/rs)", &s.native);
    line("jvm (java/kt)", &s.jvm);
    line("ui (html/css/js)", &s.ui);
    line("assets", &s.assets);
    // Garde-fou anti-conflit : un même stem en 2 langages ≠ ns isolé.
    let mut seen = std::collections::BTreeMap::new();
    for p in s.juv.iter().chain(&s.native).chain(&s.jvm) {
        if let Some(st) = p.file_stem() {
            let key = st.to_string_lossy().into_owned();
            if let Some(prev) = seen.insert(key.clone(), p.clone()) {
                eprintln!(
                    "  [conflit] '{key}' existe en {} ET {} — namespaces isolés requis",
                    prev.display(),
                    p.display()
                );
            }
        }
    }
    s
}
