//! `juv ide install` — installs editor support (syntax
//! highlighting + `.juv` icon) into all detected VS Code-family
//! IDEs. The `editors/vscode/` files are **embedded in the
//! binary** (`include_str!`/`include_bytes!`):
//! zéro fichier externe, zéro téléchargement, marche partout.

use std::path::{Path, PathBuf};

/// Extension content, embedded at compile time.
const FILES: &[(&str, &[u8])] = &[
    ("package.json", include_bytes!("../../../editors/vscode/package.json")),
    ("extension.js", include_bytes!("../../../editors/vscode/extension.js")),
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

/// Préfixe du dossier d'extension — suffixe = `CARGO_PKG_VERSION`
/// (Cargo.toml = single source of truth for the version).
const EXT_PREFIX: &str = "fjjjuv.juv-language-";

fn ext_dir() -> String {
    format!("{EXT_PREFIX}{}", env!("CARGO_PKG_VERSION"))
}

/// `package.json` embedded with `"version"` replaced by the
/// vraie version du CLI (splice texte — zéro dépendance).
fn pkg_json() -> Vec<u8> {
    let raw = include_bytes!("../../../editors/vscode/package.json");
    let s = String::from_utf8_lossy(raw);
    let out = s
        .find("\"version\"")
        .and_then(|i| {
            let rest = &s[i + 9..];
            let c = rest.find(':')?;
            let v = &rest[c + 1..];
            let a = v.find('"')?;
            let b = v[a + 1..].find('"')? + a + 2;
            Some((i + 9 + c + 1 + a, i + 9 + c + 1 + b))
        })
        .map(|(a, b)| {
            format!("{}\"{}\"{}", &s[..a], env!("CARGO_PKG_VERSION"), &s[b..])
        })
        .unwrap_or_else(|| s.into_owned());
    out.into_bytes()
}

/// Extension subfolders of VS Code-family IDEs.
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

/// Existing extension folders on the machine.
fn detect() -> Vec<PathBuf> {
    let Some(h) = home() else { return Vec::new() };
    IDES.iter()
        .map(|d| h.join(d).join("extensions"))
        .filter(|p| p.is_dir())
        .collect()
}

fn install_into(ext_root: &Path) -> Result<PathBuf, String> {
    let dst = ext_root.join(ext_dir());
    // One Juv extension per IDE: purge earlier
    // versions (common prefix, ≠ target) — else two competing
    // `.juv` stay registered after an update.
    if let Ok(rd) = std::fs::read_dir(ext_root) {
        for e in rd.flatten() {
            let p = e.path();
            if p != dst
                && p.is_dir()
                && e.file_name()
                    .to_str()
                    .is_some_and(|s| s.starts_with(EXT_PREFIX))
            {
                let _ = std::fs::remove_dir_all(&p);
            }
        }
    }
    let pkg = pkg_json();
    for (rel, data) in FILES {
        let p = dst.join(rel);
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par).map_err(|e| e.to_string())?;
        }
        let body = if *rel == "package.json" { pkg.as_slice() } else { *data };
        std::fs::write(&p, body).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(dst)
}

/// `juv ide [--remove]` — installs (or removes) editor support.
pub fn ide(args: &[String]) -> i32 {
    let roots = detect();
    if roots.is_empty() {
        eprintln!("{}", crate::lang::t(
            "ide: aucun IDE de la famille VS Code détecté \
             (~/.vscode, ~/.windsurf, ~/.devin, ~/.cursor…)",
            "ide: no VS Code-family IDE detected \
             (~/.vscode, ~/.windsurf, ~/.devin, ~/.cursor…)"));
        return 1;
    }
    if args.iter().any(|a| a == "--remove") {
        return crate::ides::ide_remove(&roots, EXT_PREFIX);
    }
    let mut n = 0;
    for r in &roots {
        match install_into(r) {
            Ok(dst) => {
                n += 1;
                eprintln!("  [{}] {}", crate::lang::t("installé", "installed"), dst.display());
            }
            Err(e) => eprintln!("  [{}] {}: {e}", crate::lang::t("erreur", "error"), r.display()),
        }
    }
    if crate::lang::en() {
        eprintln!(
            "Juv support installed in {n} IDE(s) — .juv icon + highlighting, \
             global settings untouched.\n\
             \x20 Just reload: Ctrl+Shift+P → Developer: Reload Window."
        );
    } else {
        eprintln!(
            "Support Juv installé dans {n} IDE(s) — icône .juv + coloration, \
             sans toucher aux réglages globaux.\n\
             \x20 Il ne reste qu'à recharger : Ctrl+Shift+P → \
             Developer: Reload Window."
        );
    }
    0
}
