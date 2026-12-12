//! `juv build <cible> [dir]` (M9) — manifeste `app.juv` → scan →
//! generators → native package when the OS allows (named
//! abstention otherwise: the `.juvbuild/` is still delivered).

use crate::{bgen, bman, bmob, bscan, bx, pkg};
use std::path::{Path, PathBuf};

fn read_manifest(dir: &Path) -> Result<bman::Manifest, i32> {
    let p = dir.join("app.juv");
    let src = std::fs::read_to_string(&p).map_err(|_| {
        eprintln!("{}", juv_rt::terr!("{}: unreadable — an app.juv file is required", "{}: illisible — un fichier app.juv est requis", p.display()));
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

/// Desktop: manifests always generated (SDK-less snapshot),
/// self-extracting exe if target = host OS, abstention else.
fn desktop(m: &bman::Manifest, dir: &Path, target: &str, jb: &Path) -> i32 {
    bmob::write_gen(&jb.join("AndroidManifest.xml"), &bgen::android_manifest(m));
    bmob::write_gen(&jb.join("Info.plist"), &bgen::info_plist(m));
    let scan = bscan::scan(dir);
    let files = bmob::bundle(dir, &scan);
    if files.is_empty() {
        eprintln!("{}", juv_rt::terr!("no .juv source to embed", "aucune source .juv à embarquer"));
        return 1;
    }
    if !host_ok(target) {
        if target == "linux" {
            // musl = self-contained in rustup → real ELF possible
            return bx::try_linux(m, &files, jb);
        }
        eprintln!(
            "{}",
            juv_rt::terr!(
                "target '{target}': cross-compilation — run `juv build {target}`\n\
                 \x20 on a {target} machine (.juvbuild/ is ready here)",
                "cible '{target}' : cross-compilation — exécutez `juv build {target}`\n\
                 \x20 sur une machine {target} (le .juvbuild/ est prêt ici)"
            )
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
            eprintln!("{}", juv_rt::terr!("[ok] {} — run it directly", "[ok] {} — lancez-le directement", out.display()));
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
        eprintln!("{}", juv_rt::terr!("target expected : windows|linux|macos|android|ios", "cible attendue : windows|linux|macos|android|ios"));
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

/// `juv dev` — USB on-device hot-reload: requires `adb`.
pub fn dev(args: &[String]) -> i32 {
    let _ = args;
    match std::process::Command::new("adb").arg("devices").output() {
        Ok(o) if !o.stdout.is_empty() => {
            eprintln!("{}", juv_rt::terr!("adb found — plug in the USB bridge (M9.3 next)", "adb présent — pont USB à brancher (M9.3 suite)"));
            0
        }
        _ => {
            eprintln!("{}", juv_rt::terr!("juv dev : `adb` not found — install Android platform-tools", "juv dev : `adb` introuvable — installez Android platform-tools"));
            1
        }
    }
}

/// Runs the embedded payload (self-extracting exe, M9.2).
pub fn run_payload(files: &[(String, Vec<u8>)]) -> i32 {
    let dir = match pkg::extract(files) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("extraction du paquet: {e}");
            return 1;
        }
    };
    // `main` read from the embedded manifest; else main.juv.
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
