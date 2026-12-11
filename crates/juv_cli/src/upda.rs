//! `juv update --apply` — downloads the release's `juv.exe`
//! and atomically replaces the current binary. Rollback if
//! l'écriture échoue.

use std::process::Command;

use crate::upd::curl;

/// Git token from the credential manager (same auth as `git push`) —
/// needed to download assets of a PRIVATE repo.
fn gh_token() -> Option<String> {
    let mut c = Command::new("git");
    c.args(["credential-manager", "get"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());
    let mut p = c.spawn().ok()?;
    use std::io::Write;
    let _ = p.stdin.take()?.write_all(b"protocol=https\nhost=github.com\n\n");
    let out = p.wait_with_output().ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("password=").map(String::from))
}

const REPO: &str = "fjjjuv/juv";

/// Id of asset `name` in the API's `releases/latest` JSON.
fn asset_id(json: &str, name: &str) -> Option<u64> {
    let i = json.find(&format!("\"name\": \"{name}\""))?;
    let j = json[..i].rfind("\"id\":")? + 5;
    let num: String = json[j..]
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    num.parse().ok()
}

/// Asset download: anonymous first (future public repo).
/// On a private repo, `releases/…/download/` rejects Bearer
/// (HTML endpoint) — must go through the API: `releases/latest` →
/// id de l'asset → `Accept: application/octet-stream` + token.
fn download(url: &str, timeout_s: u8) -> Result<Vec<u8>, String> {
    if let Ok(b) = curl(url, timeout_s, None) {
        return Ok(b);
    }
    let t = gh_token().ok_or(juv_rt::terr!("private asset: no git token", "asset privé : pas de token git"))?;
    let rel_b = curl(
        &format!("https://api.github.com/repos/{REPO}/releases/latest"),
        timeout_s,
        Some(&t),
    )?;
    let rel = String::from_utf8_lossy(&rel_b);
    let name = url.rsplit('/').next().unwrap_or("juv.exe");
    let id = asset_id(&rel, name).ok_or(juv_rt::terr!("asset {name} missing", "asset {name} absent"))?;
    let mut c = Command::new("curl");
    c.args(["-sfL", "--max-time", &timeout_s.to_string()])
        .arg("-H")
        .arg("Accept: application/octet-stream")
        .arg("-H")
        .arg(format!("Authorization: Bearer {t}"));
    let o = c
        .arg(format!("https://api.github.com/repos/{REPO}/releases/assets/{id}"))
        .output()
        .map_err(|e| format!("curl : {e}"))?;
    if o.status.success() {
        Ok(o.stdout)
    } else {
        Err(format!("asset {id} → code {}", o.status.code().unwrap_or(-1)))
    }
}

/// Downloads the new `juv.exe` then drops it in place of the
/// current binary. Rollback if the write fails.
pub(crate) fn apply(exe_url: &str) -> Result<(), String> {
    if exe_url.is_empty() {
        return Err(juv_rt::terr!("no juv.exe asset in latest.json", "pas d'asset juv.exe dans latest.json"));
    }
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    let body = download(exe_url, 60)?;
    let old = cur.with_extension("old.exe");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&cur, &old).map_err(|e| format!("rename : {e}"))?;
    if let Err(e) = std::fs::write(&cur, &body) {
        let _ = std::fs::rename(&old, &cur); // rollback
        return Err(juv_rt::terr!("write: {e}", "écriture : {e}"));
    }
    Ok(())
}
