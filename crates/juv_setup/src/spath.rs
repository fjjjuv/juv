//! Windows user PATH — read/append via the HKCU registry
//! (`reg query`/`reg add`), no winreg crate. REG_EXPAND_SZ keeps
//! %VAR% unexpanded; setx is avoided (1024-char truncation).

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

/// Current user PATH (empty string if the value does not exist).
pub fn user_path() -> String {
    reg(&["query", r"HKCU\Environment", "/v", "Path"])
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.trim_start().starts_with("Path"))
                .map(|l| l.splitn(2, "REG_").nth(1).unwrap_or("").to_string())
        })
        .map(|rest| {
            // "REG_EXPAND_SZ    <value>" → skip the type
            rest.split_whitespace()
                .skip(1)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// Appends `dir` to the user PATH if absent (case-insensitive).
/// Returns true if the PATH was modified.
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
