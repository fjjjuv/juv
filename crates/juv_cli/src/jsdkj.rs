//! Auto-install of the portable JDK + rustup targets — invoked by
//! `juv build` so nothing is missing on the host.
//! JDK: Temurin 21 (Adoptium) → `~/.juvsdk/jdk`, found by
//! `jsdk::jdk_tool` before JAVA_HOME/PATH.

use std::path::Path;
use std::process::Command;

use crate::jsdk;
use crate::jsdki::download;

/// Portable JDK → `~/.juvsdk/jdk` if the system has none —
/// `javac`/`keytool` are required by `build android`.
pub fn ensure_jdk() -> Result<(), String> {
    if jsdk::jdk_tool("javac").is_some() && jsdk::jdk_tool("keytool").is_some() {
        return Ok(());
    }
    let (os, arch) = (
        if cfg!(windows) {
            "windows"
        } else if cfg!(target_os = "macos") {
            "mac"
        } else {
            "linux"
        },
        if cfg!(target_arch = "aarch64") { "aarch64" } else { "x64" },
    );
    let url = format!(
        "https://api.adoptium.net/v3/binary/latest/21/ga/{os}/{arch}/jdk/hotspot/normal/eclipse"
    );
    let dl = jsdk::sdk_dir().join("dl");
    let _ = std::fs::create_dir_all(&dl);
    let pkg = dl.join(if os == "windows" { "jdk.zip" } else { "jdk.tar.gz" });
    if !pkg.exists() {
        eprintln!("{}", juv_rt::terr!("  [jdk] downloading Temurin 21 (~190 MiB)…", "  [jdk] téléchargement Temurin 21 (~190 Mio)…"));
        download(&url, &pkg)?;
    }
    eprintln!("  [jdk] extraction…");
    unzip(&pkg, &jsdk::sdk_dir())?;
    // the archive contains `jdk-21.x.y+Z/` → normalize to `jdk/`.
    let jdk = jsdk::sdk_dir().join("jdk");
    if !jdk.join("bin").exists() {
        if let Ok(rd) = std::fs::read_dir(jsdk::sdk_dir()) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("jdk-") && e.path().join("bin").exists() {
                    let _ = std::fs::rename(e.path(), &jdk);
                    break;
                }
            }
        }
    }
    (jsdk::jdk_tool("javac").is_some())
        .then_some(())
        .ok_or_else(|| juv_rt::terr!("JDK: installation failed", "JDK : installation échouée"))
}

/// zip/tar.gz → dest: `tar` (bsdtar reads zips), else `unzip`,
/// else Expand-Archive (Windows).
fn unzip(pkg: &Path, dest: &Path) -> Result<(), String> {
    let try_status = |prog: &str, args: Vec<String>| {
        Command::new(prog).args(args).status().ok().is_some_and(|s| s.success())
    };
    let d = dest.display().to_string();
    let p = pkg.display().to_string();
    if try_status("tar", vec!["-xf".into(), p.clone(), "-C".into(), d.clone()])
        || try_status("unzip", vec!["-q".into(), p.clone(), "-d".into(), d.clone()])
        || (cfg!(windows)
            && try_status(
                "powershell",
                vec!["-NoProfile".into(), "-c".into(), format!("Expand-Archive -Force '{p}' '{d}'")],
            ))
    {
        Ok(())
    } else {
        Err(juv_rt::terr!("extraction failed: {}", "extraction échouée : {}", pkg.display()))
    }
}

/// `rustup target add <triple>` if the target is missing (idempotent).
pub fn rust_target_add(triple: &str) -> Result<(), String> {
    let out = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .map_err(|e| format!("rustup : {e}"))?;
    if String::from_utf8_lossy(&out.stdout).lines().any(|l| l == triple) {
        return Ok(());
    }
    eprintln!("  [rustup] target add {triple}…");
    let st = Command::new("rustup")
        .args(["target", "add", triple])
        .status()
        .map_err(|e| format!("rustup : {e}"))?;
    st.success().then_some(()).ok_or_else(|| juv_rt::terr!("rustup target add {triple} failed", "rustup target add {triple} a échoué"))
}
