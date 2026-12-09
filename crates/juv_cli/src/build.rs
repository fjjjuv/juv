//! `juv build <cible> [dir]` (M9) — manifeste `app.juv` → scan →
//! générateurs → paquet natif quand l'OS le permet (abstention
//! nommée sinon : le `.juvbuild/` reste livré).

use crate::{bgen, bman, bmob, bscan, bx, pkg};
use std::path::{Path, PathBuf};

fn read_manifest(dir: &Path) -> Result<bman::Manifest, i32> {
    let p = dir.join("app.juv");
    let src = std::fs::read_to_string(&p).map_err(|_| {
        eprintln!("{}: illisible — un fichier app.juv est requis", p.display());
        2
    })?;
    bman::parse(&src).map_err(|e| {
        eprintln!("{e}");
        1
    })
}

fn host_ok(target: &str) -> bool {
    (target == "windows" && cfg!(windows))
        || (target == "linux" && cfg!(target_os = "linux"))
        || (target == "macos" && cfg!(target_os = "macos"))
}

/// Desktop : manifests toujours générés (snapshot sans SDK), exe
/// auto-extractible si la cible = OS hôte, abstention sinon.
fn desktop(m: &bman::Manifest, dir: &Path, target: &str, jb: &Path) -> i32 {
    bmob::write_gen(&jb.join("AndroidManifest.xml"), &bgen::android_manifest(m));
    bmob::write_gen(&jb.join("Info.plist"), &bgen::info_plist(m));
    let scan = bscan::scan(dir);
    let files = bmob::bundle(dir, &scan);
    if files.is_empty() {
        eprintln!("aucune source .juv à embarquer");
        return 1;
    }
    if !host_ok(target) {
        if target == "linux" {
            // musl = self-contained dans rustup → vrai ELF possible
            return bx::try_linux(m, &files, jb);
        }
        eprintln!(
            "cible '{target}' : cross-compilation — exécutez `juv build {target}`\n\
             \x20 sur une machine {target} (le .juvbuild/ est prêt ici)"
        );
        return 0;
    }
    let exe = std::env::current_exe().expect("current_exe");
    let out = jb.join(format!(
        "{}{}",
        m.name.replace(' ', "_"),
        if cfg!(windows) { ".exe" } else { "" }
    ));
    match pkg::write_payload(&exe, &out, &files) {
        Ok(()) => {
            eprintln!("[ok] {} — lancez-le directement", out.display());
            0
        }
        Err(e) => {
            eprintln!("empaquetage: {e}");
            1
        }
    }
}

/// Entrée `juv build`.
pub fn build(args: &[String]) -> i32 {
    let target = args.first().map(String::as_str).unwrap_or("");
    let dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
    if !matches!(target, "windows" | "linux" | "macos" | "android" | "ios") {
        eprintln!("cible attendue : windows|linux|macos|android|ios");
        return 2;
    }
    let m = match read_manifest(&dir) {
        Ok(m) => m,
        Err(c) => return c,
    };
    let jb = dir.join(".juvbuild").join(target);
    match target {
        "android" => bmob::android(&m, &dir, &jb),
        "ios" => bmob::ios(&m, &dir, &jb),
        t => desktop(&m, &dir, t, &jb),
    }
}

/// `juv dev` — hot-reload sur appareil USB : exige `adb`.
pub fn dev(args: &[String]) -> i32 {
    let _ = args;
    match std::process::Command::new("adb").arg("devices").output() {
        Ok(o) if !o.stdout.is_empty() => {
            eprintln!("adb présent — pont USB à brancher (M9.3 suite)");
            0
        }
        _ => {
            eprintln!("juv dev : `adb` introuvable — installez Android platform-tools");
            1
        }
    }
}

/// Exécute le payload embarqué (exe auto-extractible, M9.2).
pub fn run_payload(files: &[(String, Vec<u8>)]) -> i32 {
    let dir = match pkg::extract(files) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("extraction du paquet: {e}");
            return 1;
        }
    };
    // `main` lu dans le manifeste embarqué ; sinon main.juv.
    let from_manifest = files
        .iter()
        .find(|(n, _)| n == "app.juv")
        .and_then(|(_, d)| String::from_utf8(d.clone()).ok())
        .and_then(|s| bman::parse(&s).ok())
        .map(|m| m.main);
    let main = from_manifest
        .map(|n| dir.join(&n))
        .filter(|p| p.exists())
        .or_else(|| {
            ["main.juv", "src/main.juv"]
                .iter()
                .map(|n| dir.join(n))
                .find(|p| p.exists())
        })
        .unwrap_or_else(|| dir.join("main.juv"));
    crate::cmd::run(&[main.to_string_lossy().into_owned()])
}
