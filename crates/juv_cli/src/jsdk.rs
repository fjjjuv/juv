//! Host SDK tools for `juv build` (M9) — detection of what's needed:
//!  - `javac`/`keytool`: JDK present on the machine
//!  - SDK Android : `ANDROID_HOME`/`ANDROID_SDK_ROOT` ou `~/.juvsdk`
//!    (cmdline-tools auto-installed by `jsdki`)
//! Installation/download lives in `jsdki.rs`.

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

/// `java`/`javac`/`keytool`: path to the JDK tool if it exists.
/// Searches `~/.juvsdk/jdk` (portable JDK auto-installed by
/// `jsdki::ensure_jdk`), then `JAVA_HOME`, then PATH.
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
    // on the PATH?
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

/// Tool inside `<sdk>/build-tools/<v>/` (latest installed version).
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

/// Latest `platforms/android-N/android.jar`.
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
/// `.cmd` last: batches explode on paths with spaces.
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

/// NDK `clang.exe` (real binary — unlike `.cmd` wrappers
/// it tolerates spaces in object paths).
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

/// sdkmanager of the installed cmdline-tools.
pub fn sdkmanager() -> Option<PathBuf> {
    let p = sdk_dir()
        .join("cmdline-tools/latest/bin")
        .join(if cfg!(windows) { "sdkmanager.bat" } else { "sdkmanager" });
    p.exists().then_some(p)
}
