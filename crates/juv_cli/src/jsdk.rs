//! Outils SDK hôtes pour `juv build` (M9) — détection du nécessaire :
//!  - `javac`/`keytool` : JDK présent sur la machine
//!  - SDK Android : `ANDROID_HOME`/`ANDROID_SDK_ROOT` ou `~/.juvsdk`
//!    (cmdline-tools auto-installés par `jsdki`)
//! L'installation/téléchargement vit dans `jsdki.rs`.

use std::path::{Path, PathBuf};
use std::process::Command;

pub fn sdk_dir() -> PathBuf {
    if let Ok(v) = std::env::var("ANDROID_SDK_ROOT") {
        return PathBuf::from(v);
    }
    if let Ok(v) = std::env::var("ANDROID_HOME") {
        return PathBuf::from(v);
    }
    dirs_home().join(".juvsdk")
}

fn dirs_home() -> PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// `java`/`javac`/`keytool` : chemin vers l'outil JDK s'il existe.
/// Cherche `~/.juvsdk/jdk` (JDK portable auto-installé par
/// `jsdki::ensure_jdk`), puis `JAVA_HOME`, puis le PATH.
pub fn jdk_tool(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.into() };
    let local = sdk_dir().join("jdk/bin").join(&exe);
    if local.exists() {
        return Some(local);
    }
    if let Ok(home) = std::env::var("JAVA_HOME") {
        let p = Path::new(&home).join("bin").join(&exe);
        if p.exists() {
            return Some(p);
        }
    }
    // sur le PATH ?
    let out = Command::new(if cfg!(windows) { "where" } else { "which" })
        .arg(&exe)
        .output()
        .ok()?;
    if out.status.success() {
        let first = String::from_utf8_lossy(&out.stdout);
        return first.lines().next().map(|l| PathBuf::from(l.trim()));
    }
    None
}

/// Outil dans `<sdk>/build-tools/<v>/` (dernière version installée).
pub fn build_tool(name: &str) -> Option<PathBuf> {
    let bt = sdk_dir().join("build-tools");
    let mut vers: Vec<_> = std::fs::read_dir(bt).ok()?.flatten().collect();
    vers.sort_by_key(|e| e.file_name());
    for v in vers.iter().rev() {
        for ext in ["", ".bat", ".exe"] {
            let p = v.path().join(format!("{name}{ext}"));
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// `platforms/android-N/android.jar` le plus récent.
pub fn android_jar() -> Option<PathBuf> {
    let pf = sdk_dir().join("platforms");
    let mut vers: Vec<_> = std::fs::read_dir(pf).ok()?.flatten().collect();
    vers.sort_by_key(|e| e.file_name());
    vers.iter()
        .rev()
        .map(|v| v.path().join("android.jar"))
        .find(|p| p.exists())
}

/// `ndk/<v>/toolchains/llvm/prebuilt/<host>/bin/` — linker clang NDK.
/// `.cmd` en dernier : les batch explosent sur les chemins avec espaces.
pub fn ndk_clang(abi_triple: &str, api: u32) -> Option<PathBuf> {
    let ndk = sdk_dir().join("ndk");
    let mut vers: Vec<_> = std::fs::read_dir(ndk).ok()?.flatten().collect();
    vers.sort_by_key(|e| e.file_name());
    let host = if cfg!(windows) { "windows-x86_64" } else { "linux-x86_64" };
    for v in vers.iter().rev() {
        let bin = v.path().join("toolchains/llvm/prebuilt").join(host).join("bin");
        for ext in [".exe", "", ".cmd"] {
            let p = bin.join(format!("{abi_triple}{api}-clang{ext}"));
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// `clang.exe` du NDK (vrai binaire — contrairement aux wrappers
/// `.cmd` il tolère les espaces dans les chemins d'objets).
pub fn ndk_clang_exe() -> Option<PathBuf> {
    let ndk = sdk_dir().join("ndk");
    let mut vers: Vec<_> = std::fs::read_dir(ndk).ok()?.flatten().collect();
    vers.sort_by_key(|e| e.file_name());
    let host = if cfg!(windows) { "windows-x86_64" } else { "linux-x86_64" };
    vers.iter().rev().find_map(|v| {
        let p = v
            .path()
            .join("toolchains/llvm/prebuilt")
            .join(host)
            .join("bin")
            .join(if cfg!(windows) { "clang.exe" } else { "clang" });
        p.exists().then_some(p)
    })
}

/// sdkmanager des cmdline-tools installés.
pub fn sdkmanager() -> Option<PathBuf> {
    let p = sdk_dir()
        .join("cmdline-tools/latest/bin")
        .join(if cfg!(windows) { "sdkmanager.bat" } else { "sdkmanager" });
    p.exists().then_some(p)
}
