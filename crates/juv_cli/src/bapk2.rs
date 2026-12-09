//! Helpers de `bapk` (M9) : `libjuv.so` via cargo+clang NDK,
//! keystore debug auto-généré, parcours de fichiers par extension.

use std::path::{Path, PathBuf};

use crate::jsdk;

/// Racine du workspace juv : ancêtre de `current_exe()` contenant
/// `crates/juv_ffi/Cargo.toml` (juv.exe vit sous `<ws>/target/<prof>/`).
/// Surcharge possible : `JUV_WS`.
pub(crate) fn workspace() -> Result<PathBuf, String> {
    if let Ok(w) = std::env::var("JUV_WS") {
        return Ok(PathBuf::from(w));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.ancestors()
        .find(|p| p.join("crates/juv_ffi/Cargo.toml").exists())
        .map(|p| p.to_path_buf())
        .ok_or_else(|| {
            "workspace juv introuvable depuis le binaire — définir JUV_WS".into()
        })
}

/// `libjuv.so` pour Android : `cargo -p juv_ffi --target
/// aarch64-linux-android`. Linker = `clang.exe` du NDK DIRECTEMENT
/// (les `.cmd` batch explosent sur les chemins avec espaces) +
/// `--target=aarch64-linux-android24` en link-arg. Le build tourne
/// depuis la racine du workspace (le `.juv` de l'app vit ailleurs).
pub fn build_libjuv(jb: &Path) -> Result<PathBuf, String> {
    let clang = jsdk::ndk_clang_exe()
        .ok_or("clang.exe NDK absent")?;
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
                "-C link-arg=--target=aarch64-linux-android24".into(),
            ),
        ],
        Some(&ws),
    )?;
    let so = ["libjuv_ffi.so", "libjuv.so"]
        .iter()
        .map(|n| ws.join(format!("target/aarch64-linux-android/release/{n}")))
        .find(|p| p.exists())
        .ok_or("libjuv.so produite introuvable")?;
    // `aapt add` : nom d'entrée = chemin relatif au CWD → `lib/…`
    // (convention .apk ; `jniLibs/` reste pour le projet gradle).
    let dst = jb.join("lib/arm64-v8a/libjuv.so");
    let _ = std::fs::create_dir_all(dst.parent().unwrap());
    std::fs::copy(&so, &dst).map_err(|e| format!("copie .so : {e}"))?;
    let gradle_dst = jb.join("jniLibs/arm64-v8a/libjuv.so");
    let _ = std::fs::create_dir_all(gradle_dst.parent().unwrap());
    let _ = std::fs::copy(&so, &gradle_dst);
    Ok(dst)
}

/// Keystore debug auto-généré (`keytool` du JDK) — nommé, stable.
pub fn debug_keystore(jb: &Path) -> Result<PathBuf, String> {
    let ks = jb.join("juv-debug.keystore");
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

/// Récursif : collecte les fichiers d'extension `ext` sous `d`.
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
