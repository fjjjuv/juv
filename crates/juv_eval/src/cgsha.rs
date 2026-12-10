//! Cache de la bibliothèque cristal : empreinte FNV-1a de la
//! source C émise, persistée dans `<lib>.sha` — gcc ne tourne
//! que si la source a changé ; une dll identique est rechargée
//! directement via dlopen (zéro recompilation entre runs).

use std::path::Path;

/// `true` si `lib` existe ET son `.sha` contient l'empreinte de `src`.
pub(crate) fn fresh(lib: &Path, src: &str) -> bool {
    lib.exists()
        && std::fs::read_to_string(lib.with_extension("sha"))
            .map(|s| s.trim() == fnv1a(src))
            .unwrap_or(false)
}

/// Persiste l'empreinte de `src` à côté de `lib` (post-build_lib).
pub(crate) fn stamp(lib: &Path, src: &str) {
    let _ = std::fs::write(lib.with_extension("sha"), fnv1a(src));
}

/// FNV-1a 64 bits hex — stable entre runs, zéro dépendance.
fn fnv1a(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
