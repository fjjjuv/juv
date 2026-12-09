//! PATH utilisateur Windows — lecture/ajout via le registre HKCU
//! (`reg query`/`reg add`), sans crate winreg. REG_EXPAND_SZ pour
//! garder les %VAR% non expansés ; setx est évité (troncature 1024).

use std::path::Path;
use std::process::Command;

fn reg(args: &[&str]) -> Result<String, String> {
    let o = Command::new("reg")
        .args(args)
        .output()
        .map_err(|e| format!("reg : {e}"))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).into_owned())
    }
}

/// PATH utilisateur actuel (chaîne vide si la valeur n'existe pas).
pub fn user_path() -> String {
    reg(&["query", r"HKCU\Environment", "/v", "Path"])
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.trim_start().starts_with("Path"))
                .map(|l| l.splitn(2, "REG_").nth(1).unwrap_or("").to_string())
        })
        .map(|rest| {
            // "REG_EXPAND_SZ    <valeur>" → saute le type
            rest.split_whitespace()
                .skip(1)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// Ajoute `dir` au PATH utilisateur si absent (insensible à la casse).
/// Retourne true si le PATH a été modifié.
pub fn add_to_path(dir: &Path) -> Result<bool, String> {
    let d = dir.display().to_string();
    let cur = user_path();
    let already = cur
        .split(';')
        .any(|e| e.trim().eq_ignore_ascii_case(&d));
    if already {
        return Ok(false);
    }
    let new = if cur.trim().is_empty() {
        d
    } else {
        format!("{};{}", cur.trim_end_matches(';'), d)
    };
    if new.len() > 1900 {
        eprintln!("  [avertissement] PATH > 1900 car. — ajout risqué");
    }
    reg(&[
        "add", r"HKCU\Environment", "/v", "Path",
        "/t", "REG_EXPAND_SZ", "/d", &new, "/f",
    ])?;
    Ok(true)
}
