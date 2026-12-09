//! `.apk` réel (M9) — pipeline classique sans gradle :
//! `javac` (android.jar) → `d8` → `aapt package` (+`add` dex+so) →
//! `zipalign` → `apksigner` (keystore debug généré par `keytool`).
//! Les helpers (libjuv.so/keystore/walkers) vivent dans `bapk2`.
//! Chaque étape log ; manque → `Err` nommé → abstention propre.

use std::path::Path;
use std::process::Command;

use crate::jsdk;

pub(crate) fn run(
    cmd: &Path,
    args: &[String],
    tag: &str,
    envs: &[(&str, String)],
) -> Result<(), String> {
    run_cwd(cmd, args, tag, envs, None)
}

pub(crate) fn run_cwd(
    cmd: &Path,
    args: &[String],
    tag: &str,
    envs: &[(&str, String)],
    cwd: Option<&Path>,
) -> Result<(), String> {
    eprintln!("  [apk] {} {}", cmd.display(), args.join(" "));
    let mut c = Command::new(cmd);
    c.args(args)
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit());
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    match c.status() {
        Ok(s) if s.success() => Ok(()),
        _ => Err(format!("{tag} a échoué ({})", cmd.display())),
    }
}

/// Assure les outils : JDK + sdkmanager → platform+build-tools+NDK.
pub fn ensure_tools() -> Result<(), String> {
    if jsdk::jdk_tool("javac").is_none() || jsdk::jdk_tool("keytool").is_none() {
        return Err("JDK absent (javac/keytool) — installez un JDK".into());
    }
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

/// Pipeline complet → `<name>.apk` signé. `Err` nommé sinon.
pub fn real_apk(m: &crate::bman::Manifest, jb: &Path) -> Result<String, String> {
    ensure_tools()?;
    let jar = jsdk::android_jar().ok_or("android.jar absent")?;
    let so = crate::bapk2::build_libjuv(jb)?;
    // 1) javac — toutes les .java du projet
    let classes = jb.join("classes");
    let _ = std::fs::create_dir_all(&classes);
    let mut java_files = Vec::new();
    crate::bapk2::walk(&jb.join("app/src/main/java"), "java", &mut java_files);
    let mut args = vec![
        "--release".into(), "11".into(), // d8 <= class v55-64 ; JDK21 sort v65
        "-cp".into(), jar.display().to_string(),
        "-d".into(), classes.display().to_string(),
    ];
    args.extend(java_files);
    run(&jsdk::jdk_tool("javac").unwrap(), &args, "javac", &[])?;
    // 2) d8 — classes → classes.dex
    let mut cls = Vec::new();
    crate::bapk2::walk(&classes, "class", &mut cls);
    let d8 = jsdk::build_tool("d8").ok_or("d8 absent")?;
    let mut d8args = vec![
        "--lib".into(), jar.display().to_string(),
        "--output".into(), jb.display().to_string(),
    ];
    d8args.extend(cls);
    run(&d8, &d8args, "d8", &[])?;
    // 3) aapt package + add dex + libjuv.so
    let aapt = jsdk::build_tool("aapt").ok_or("aapt absent")?;
    let unsigned = jb.join("app-unsigned.apk");
    run(
        &aapt,
        &[
            "package".into(), "-f".into(),
            "-M".into(), jb.join("app/src/main/AndroidManifest.xml").display().to_string(),
            "-A".into(), jb.join("app/src/main/assets").display().to_string(),
            "-I".into(), jar.display().to_string(),
            "-F".into(), unsigned.display().to_string(),
        ],
        "aapt package",
        &[],
    )?;
    // `aapt add` résout les chemins depuis le CWD → courir dans jb
    // (noms d'entrées zip = chemins relatifs corrects) : l'apk cible
    // s'y nomme par son simple `file_name`.
    run_cwd(
        &aapt,
        &[
            "add".into(),
            unsigned.file_name().unwrap().to_string_lossy().into_owned(),
            "classes.dex".into(),
            format!("lib/arm64-v8a/{}", so.file_name().unwrap().to_string_lossy()),
        ],
        "aapt add",
        &[],
        Some(jb),
    )?;
    // 4) zipalign + 5) apksigner (keystore debug auto-généré)
    let aligned = jb.join("app-aligned.apk");
    run(
        &jsdk::build_tool("zipalign").ok_or("zipalign absent")?,
        &["-f".into(), "4".into(), unsigned.display().to_string(), aligned.display().to_string()],
        "zipalign",
        &[],
    )?;
    let ks = crate::bapk2::debug_keystore(jb)?;
    let out = jb.join(format!("{}.apk", m.name.replace(' ', "_")));
    run(
        &jsdk::build_tool("apksigner").ok_or("apksigner absent")?,
        &[
            "sign".into(), "--ks".into(), ks.display().to_string(),
            "--ks-pass".into(), "pass:android".into(),
            "--key-pass".into(), "pass:android".into(),
            "--out".into(), out.display().to_string(),
            aligned.display().to_string(),
        ],
        "apksigner",
        &[],
    )?;
    Ok(out.display().to_string())
}
