//! `juv ide install` — installe le support éditeur (coloration
//! syntaxique + icône `.juv`) dans tous les IDE de la famille
//! VS Code détectés. Les fichiers de `editors/vscode/` sont
//! **embarqués dans le binaire** (`include_str!`/`include_bytes!`) :
//! zéro fichier externe, zéro téléchargement, marche partout.

use std::path::{Path, PathBuf};

/// Contenu de l'extension, embarqué à la compilation.
const FILES: &[(&str, &[u8])] = &[
    ("package.json", include_bytes!("../../../editors/vscode/package.json")),
    ("extension.js", include_bytes!("../../../editors/vscode/extension.js")),
    ("icon-theme.json", include_bytes!("../../../editors/vscode/icon-theme.json")),
    (
        "language-configuration.json",
        include_bytes!("../../../editors/vscode/language-configuration.json"),
    ),
    ("icons/juv-icon.svg", include_bytes!("../../../editors/vscode/icons/juv-icon.svg")),
    (
        "syntaxes/juv.tmLanguage.json",
        include_bytes!("../../../editors/vscode/syntaxes/juv.tmLanguage.json"),
    ),
];

const EXT_DIR: &str = "fjjjuv.juv-language-0.1.0";

/// Sous-dossiers d'extensions des IDE de la famille VS Code.
const IDES: &[&str] = &[
    ".vscode",
    ".windsurf",
    ".devin",
    ".cursor",
    ".vscodium",
    ".windsurf-next",
    ".vscode-oss",
];

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
}

/// Dossiers d'extensions existants sur la machine.
fn detect() -> Vec<PathBuf> {
    let Some(h) = home() else { return Vec::new() };
    IDES.iter()
        .map(|d| h.join(d).join("extensions"))
        .filter(|p| p.is_dir())
        .collect()
}

fn install_into(ext_root: &Path) -> Result<PathBuf, String> {
    let dst = ext_root.join(EXT_DIR);
    for (rel, data) in FILES {
        let p = dst.join(rel);
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, data).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(dst)
}

/// `juv ide [--remove]` — installe (ou retire) le support éditeur.
pub fn ide(args: &[String]) -> i32 {
    let roots = detect();
    if roots.is_empty() {
        eprintln!("ide: aucun IDE de la famille VS Code détecté \
                   (~/.vscode, ~/.windsurf, ~/.devin, ~/.cursor…)");
        return 1;
    }
    if args.iter().any(|a| a == "--remove") {
        return crate::ides::ide_remove(&roots, EXT_DIR);
    }
    let mut n = 0;
    for r in &roots {
        match install_into(r) {
            Ok(dst) => {
                n += 1;
                eprintln!("  [installé] {}", dst.display());
            }
            Err(e) => eprintln!("  [erreur] {}: {e}", r.display()),
        }
    }
    // Auto-config : thème d'icônes activé dans chaque settings.json.
    crate::ides::post_install(&roots);
    eprintln!(
        "Support Juv installé dans {n} IDE(s) — icône + coloration + \
         thème « Juv Icons » activés automatiquement.\n\
         \x20 Il ne reste qu'à recharger : Ctrl+Shift+P → \
         Developer: Reload Window."
    );
    0
}
