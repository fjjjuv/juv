//! Helpers de `bapk` (M9) : `libjuv.so` via cargo+clang NDK,
//! auto-generated debug keystore, file walk by extension.

use std::path::{Path, PathBuf};

use crate::jsdk;

/// Ensures the tools: JDK + sdkmanager → platform+build-tools+NDK.
pub(crate) fn ensure_tools() -> Result<(), String> {
    crate::jsdkj::ensure_jdk()?;
    crate::jsdkj::rust_target_add("aarch64-linux-android")?;
    crate::jsdki::bootstrap_cmdtools()?;
    if jsdk::android_jar().is_none() || jsdk::build_tool("aapt").is_none() {
        crate::jsdki::sdk_install(&["platforms;android-34", "build-tools;34.0.0"])?;
    }
    if jsdk::ndk_clang("aarch64-linux-android", 34).is_none()
        && jsdk::ndk_clang("aarch64-linux-android", 24).is_none()
    {
        crate::jsdki::sdk_install(&["ndk;26.1.10909125"])?;
    }
    Ok(())
}

/// Juv workspace root: ancestor of `current_exe()` containing
/// `crates/juv_ffi/Cargo.toml` (juv.exe lives under `<ws>/target/<prof>/`).
/// Overridable: `JUV_WS`.
pub(crate) fn workspace() -> Result<PathBuf, String> {
    if let Ok(w) = std::env::var("JUV_WS") {
        return Ok(PathBuf::from(w));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.ancestors()
        .find(|p| p.join("crates/juv_ffi/Cargo.toml").exists())
        .map(|p| p.to_path_buf())
        .ok_or_else(|| {
            juv_rt::terr!("juv workspace not found from the binary — set JUV_WS", "workspace juv introuvable depuis le binaire — définir JUV_WS")
        })
}

/// `libjuv.so` for Android: `cargo -p juv_ffi --target
/// aarch64-linux-android`. Linker = `clang.exe` du NDK DIRECTEMENT
/// (`.cmd` batches explode on paths with spaces) +
/// `--target=aarch64-linux-android24` en link-arg. Le build tourne
/// from the workspace root (the app's `.juv` lives elsewhere).
pub fn build_libjuv(jb: &Path) -> Result<PathBuf, String> {
    let clang = jsdk::ndk_clang_exe()
        .ok_or(juv_rt::terr!("clang.exe NDK missing", "clang.exe NDK absent"))?;
    let ws = workspace()?;
    let cargo = std::env::var("USERPROFILE")
        .map(|u| format!("{u}/.cargo/bin/cargo.exe"))
        .unwrap_or_else(|_| "cargo".into());
    crate::bapk::run_cwd(
        Path::new(&cargo),
        &[
            "build".into(),
            "-p".into(), "juv_ffi".into(),
            "--release".into(),
            "--target".into(), "aarch64-linux-android".into(),
        ],
        "libjuv.so",
        &[
            (
                "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER",
                clang.display().to_string(),
            ),
            (
                "RUSTFLAGS",
                // max-page-size=16 Ko : requis Android 15+ (N63).
                "-C link-arg=--target=aarch64-linux-android24 \
                 -C link-arg=-Wl,-z,max-page-size=16384".into(),
            ),
        ],
        Some(&ws),
    )?;
    let so = ["libjuv_ffi.so", "libjuv.so"]
        .iter()
        .map(|n| ws.join(format!("target/aarch64-linux-android/release/{n}")))
        .find(|p| p.exists())
        .ok_or(juv_rt::terr!("produced libjuv.so not found", "libjuv.so produite introuvable"))?;
    // `aapt add` : nom d'entrée = chemin relatif au CWD → `lib/…`
    // (.apk convention; `jniLibs/` stays for the gradle project).
    let dst = jb.join("lib/arm64-v8a/libjuv.so");
    let _ = std::fs::create_dir_all(dst.parent().unwrap());
    std::fs::copy(&so, &dst).map_err(|e| juv_rt::terr!(".so copy: {e}", "copie .so : {e}"))?;
    let gradle_dst = jb.join("jniLibs/arm64-v8a/libjuv.so");
    let _ = std::fs::create_dir_all(gradle_dst.parent().unwrap());
    let _ = std::fs::copy(&so, &gradle_dst);
    Ok(dst)
}

/// Auto-generated debug keystore (JDK's `keytool`) — named, stable.
pub fn debug_keystore(_jb: &Path) -> Result<PathBuf, String> {
    // Persistant dans ~/.juvsdk (comme ~/.android/debug.keystore) :
    // un keystore par build = signature différente à chaque fois →
    // les mises à jour on-device échoueraient en "signature conflict".
    let ks = crate::jsdk::sdk_dir().join("juv-debug.keystore");
    if ks.exists() {
        return Ok(ks);
    }
    let kt = jsdk::jdk_tool("keytool").unwrap();
    crate::bapk::run(
        &kt,
        &[
            "-genkeypair".into(), "-keystore".into(), ks.display().to_string(),
            "-alias".into(), "juvdebug".into(), "-keyalg".into(), "RSA".into(),
            "-keysize".into(), "2048".into(), "-validity".into(), "10000".into(),
            "-storepass".into(), "android".into(), "-keypass".into(), "android".into(),
            "-dname".into(), "CN=Juv Debug".into(), "-noprompt".into(),
        ],
        "keystore",
        &[],
    )?;
    Ok(ks)
}

/// Recursive: collects files of extension `ext` under `d`.
pub fn walk(d: &Path, ext: &str, out: &mut Vec<String>) {
    if let Ok(rd) = std::fs::read_dir(d) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, ext, out);
            } else if p.extension().is_some_and(|x| x == ext) {
                out.push(p.display().to_string());
            }
        }
    }
}
