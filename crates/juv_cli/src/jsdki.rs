//! Auto-install of the host SDK (M9) — invoked by `juv build`
//! when a tool is missing: cmdline-tools (Google zip), then
//! `sdkmanager` installs platform/build-tools/NDK. Network failure →
//! named `Err` (never a mid-build crash).

use std::path::Path;
use std::process::Command;

use crate::jsdk;

/// Installs cmdline-tools (Google zip → `~/.juvsdk/cmdline-tools/latest`).
pub fn bootstrap_cmdtools() -> Result<bool, String> {
    if jsdk::sdkmanager().is_some() {
        return Ok(true);
    }
    let dl = jsdk::sdk_dir().join("dl");
    let _ = std::fs::create_dir_all(&dl);
    let zip = dl.join(if cfg!(windows) { "cmdtools-win.zip" } else { "cmdtools-lin.zip" });
    if !zip.exists() {
        eprintln!("  [sdk] téléchargement cmdline-tools (~130 Mio)…");
        let url = if cfg!(windows) {
            "https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip"
        } else {
            "https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip"
        };
        download(url, &zip)?;
    }
    eprintln!("  [sdk] extraction cmdline-tools…");
    let st = Command::new("tar")
        .arg("-xf")
        .arg(&zip)
        .arg("-C")
        .arg(jsdk::sdk_dir())
        .status()
        .map_err(|e| format!("tar : {e}"))?;
    if !st.success() {
        return Err("extraction cmdtools.zip échouée".into());
    }
    // the zip contains `cmdline-tools/` at root — house it as `latest`
    let inner = jsdk::sdk_dir().join("cmdline-tools");
    let latest = inner.join("latest");
    let flat = inner.join("cmdline-tools");
    if flat.exists() && !latest.exists() {
        let _ = std::fs::rename(&flat, &latest);
    }
    Ok(jsdk::sdkmanager().is_some())
}

/// `sdkmanager --install pkgs` non interactif (licences acceptées).
pub fn sdk_install(pkgs: &[&str]) -> Result<(), String> {
    let Some(sm) = jsdk::sdkmanager() else {
        return Err(juv_rt::terr!("sdkmanager missing", "sdkmanager absent"));
    };
    eprintln!("  [sdk] sdkmanager install : {}", pkgs.join(" "));
    let mut c = Command::new(sm);
    c.arg(format!("--sdk_root={}", jsdk::sdk_dir().display()))
        .args(pkgs)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit());
    let mut child = c.spawn().map_err(|e| format!("sdkmanager : {e}"))?;
    if let Some(mut w) = child.stdin.take() {
        use std::io::Write;
        let _ = w.write_all(b"y\n".repeat(8).as_slice());
    }
    let st = child.wait().map_err(|e| format!("sdkmanager : {e}"))?;
    st.success().then_some(()).ok_or_else(|| "sdkmanager a échoué".into())
}

/// Download: PowerShell on Windows, curl/wget elsewhere.
pub fn download(url: &str, dst: &Path) -> Result<(), String> {
    let ok = if cfg!(windows) {
        Command::new("powershell")
            .args(["-NoProfile", "-c", "Invoke-WebRequest -Uri"])
            .arg(url)
            .arg("-OutFile")
            .arg(dst)
            .arg("-UseBasicParsing")
            .status()
    } else {
        Command::new("sh")
            .args(["-c", "curl -fSL -o \"$1\" \"$2\" || wget -O \"$1\" \"$2\"", "x"])
            .arg(dst)
            .arg(url)
            .status()
    };
    match ok {
        Ok(s) if s.success() && dst.exists() => Ok(()),
        _ => Err(format!("téléchargement échoué : {url}")),
    }
}
