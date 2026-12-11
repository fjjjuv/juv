//! `juv ide --remove` — uninstalls the extension from each IDE and
//! cleans the `"workbench.iconTheme": "juv-icons"` leftover
//! written into `settings.json` by previous versions. `juv ide`
//! (install) NEVER touches the IDE's global settings: the
//! "juv-icons" theme only covered `.juv` and masked every
//! other language icon — it is no longer written anywhere.

use std::path::{Path, PathBuf};

/// IDE extension folder → product name in APPDATA/CONFIG.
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
fn settings_path(ext_dir_name: &str) -> Option<PathBuf> {
    let prod = product(ext_dir_name)?;
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
        })?;
    Some(base.join(prod).join("User").join("settings.json"))
}

/// Retire l'entrée `"workbench.iconTheme": "juv-icons"` du texte
/// (tolerates comments/trailing commas — zero deps).
/// `None` = nothing to do: key absent or ANOTHER theme chosen
/// by the user (we never touch that).
fn strip_theme(body: &str) -> Option<String> {
    const KEY: &str = "\"workbench.iconTheme\"";
    const VAL: &str = "\"juv-icons\"";
    let i = body.find(KEY)?;
    let rest = &body[i + KEY.len()..];
    let c = rest.find(':')?;
    let v = &rest[c + 1..];
    let s = v.find('"')?;
    let e = v[s + 1..].find('"')? + s + 2;
    if &v[s..e] != VAL {
        return None;
    }
    let mut st = i;
    let mut en = i + KEY.len() + c + 1 + e;
    let after = &body[en..];
    if after.trim_start().starts_with(',') {
        en += after.len() - after.trim_start().len() + 1;
    } else {
        let prev = body[..st].trim_end();
        if prev.ends_with(',') {
            st = prev.len() - 1;
        }
    }
    Some(format!("{}{}", &body[..st], &body[en..]))
}

/// Cleans the iconTheme leftover in the IDE's settings.json
/// matching `ext_dir_name`, if it exists.
fn clean_icon_theme(ext_dir_name: &str) {
    let Some(p) = settings_path(ext_dir_name) else { return };
    let Ok(body) = std::fs::read_to_string(&p) else { return };
    if let Some(out) = strip_theme(&body) {
        let _ = std::fs::write(&p, out);
        eprintln!("  [{}] {}", crate::lang::t("nettoyé", "cleaned"),
                  crate::lang::t(&format!("workbench.iconTheme retiré de {}", p.display()),
                                 &format!("workbench.iconTheme removed from {}", p.display())));
    }
}

/// `juv ide --remove` — deletes ALL `fjjjuv.juv-language-*`
/// extension folders of each detected IDE (all versions)
/// + nettoie l'éventuel reliquat iconTheme.
pub fn ide_remove(ext_dirs: &[PathBuf], ext_prefix: &str) -> i32 {
    let mut n = 0;
    for root in ext_dirs {
        if let Ok(rd) = std::fs::read_dir(root) {
            for e in rd.flatten() {
                let name = e.file_name();
                let dst = e.path();
                if name.to_str().is_some_and(|s| s.starts_with(ext_prefix))
                    && dst.is_dir()
                {
                    match std::fs::remove_dir_all(&dst) {
                        Ok(()) => {
                            n += 1;
                            eprintln!("  [{}] {}", crate::lang::t("retiré", "removed"), dst.display());
                        }
                        Err(e) => eprintln!("  [{}] {}: {e}", crate::lang::t("erreur", "error"), dst.display()),
                    }
                }
            }
        }
        if let Some(name) = root
            .parent()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
        {
            clean_icon_theme(name);
        }
    }
    eprintln!("{}", crate::lang::t(
        &format!("Extension Juv retirée de {n} IDE(s)."),
        &format!("Juv extension removed from {n} IDE(s).")));
    0
}
