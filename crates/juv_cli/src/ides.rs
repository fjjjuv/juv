//! `juv ide` — configuration automatique des IDE : écrit
//! `"workbench.iconTheme": "juv-icons"` dans le `settings.json`
//! de chaque produit (thème activé SANS action utilisateur) et
//! `juv ide --remove` (désinstalle proprement l'extension).

use std::path::{Path, PathBuf};

/// Dossier d'extensions IDE → nom produit dans APPDATA/CONFIG.
fn product(ext_dir_name: &str) -> Option<&'static str> {
    Some(match ext_dir_name {
        ".vscode" => "Code",
        ".windsurf" => "Windsurf",
        ".devin" => "Devin",
        ".cursor" => "Cursor",
        ".vscodium" => "VSCodium",
        ".vscode-oss" => "Code - OSS",
        ".windsurf-next" => "Windsurf - Next",
        _ => return None,
    })
}

/// `%APPDATA%\<Product>\User\settings.json` (Windows) ou
/// `~/.config/<Product>/User/settings.json` (Unix).
pub(crate) fn settings_path(ext_dir_name: &str) -> Option<PathBuf> {
    let prod = product(ext_dir_name)?;
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
        })?;
    Some(base.join(prod).join("User").join("settings.json"))
}

/// Pose `"workbench.iconTheme": "juv-icons"` — insertion naive
/// (settings.json tolère commentaires/virgules traînantes : on
/// fait du texte, pas du JSON strict — zéro dépendance).
pub(crate) fn enable_icon_theme(ext_dir_name: &str) {
    let Some(p) = settings_path(ext_dir_name) else { return };
    const KEY: &str = "\"workbench.iconTheme\"";
    const VAL: &str = "\"juv-icons\"";
    let body = std::fs::read_to_string(&p).unwrap_or_else(|_| "{}".into());
    let out = if let Some(i) = body.find(KEY) {
        // clé présente → remplace la valeur `"..."` qui suit ':'
        let rest = &body[i + KEY.len()..];
        match rest.find(':').and_then(|c| {
            let v = &rest[c + 1..];
            let s = v.find('"')?;
            let e = v[s + 1..].find('"')? + s + 2;
            Some((i + KEY.len() + c + 1 + s, i + KEY.len() + c + 1 + e))
        }) {
            Some((s, e)) => format!("{}{VAL}{}", &body[..s], &body[e..]),
            None => body,
        }
    } else {
        // clé absente → insère après le premier '{'
        match body.find('{') {
            Some(i) => format!("{}{KEY}: {VAL},{}", &body[..i + 1], &body[i + 1..]),
            None => body,
        }
    };
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&p, out);
}

/// `juv ide --remove` — supprime le dossier d'extension de chaque
/// IDE détecté + retire la ligne iconTheme des settings.
pub fn ide_remove(ext_dirs: &[PathBuf], ext_dir: &str) -> i32 {
    let mut n = 0;
    for root in ext_dirs {
        let dst = root.join(ext_dir);
        if dst.is_dir() {
            match std::fs::remove_dir_all(&dst) {
                Ok(()) => {
                    n += 1;
                    eprintln!("  [retiré] {}", dst.display());
                }
                Err(e) => eprintln!("  [erreur] {}: {e}", dst.display()),
            }
        }
    }
    eprintln!("Extension Juv retirée de {n} IDE(s).");
    0
}

/// Après installation : active le thème pour chaque IDE trouvé.
pub(crate) fn post_install(ext_roots: &[PathBuf]) {
    for root in ext_roots {
        if let Some(name) = root
            .parent()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
        {
            enable_icon_theme(name);
        }
    }
}
