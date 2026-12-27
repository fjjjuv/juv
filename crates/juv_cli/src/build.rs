//! `juv build <cible> [dir]` (M9) — manifeste `app.juv` → scan →
//! generators → native package when the OS allows (named
//! abstention otherwise: the `.juvbuild/` is still delivered).

use crate::{bgen, bman, bmob, bscan, bx, pkg};
use std::path::{Path, PathBuf};

fn read_manifest(dir: &Path) -> Result<bman::Manifest, i32> {
    let p = dir.join("app.juv");
    let src = juv_eval::read_source(&p).map_err(|_| {
        eprintln!("{}", juv_rt::terr!("{}: unreadable — an app.juv file is required", "{}: illisible — un fichier app.juv est requis", p.display()));
        eprintln!("{}", juv_rt::terr!(
            "expected manifest: app {{ name = \"…\", id = \"com.x.y\", main = \"src/main.juv\" }}",
            "manifeste attendu : app {{ name = \"…\", id = \"com.x.y\", main = \"src/main.juv\" }}"));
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
    // F5 — seul le manifeste de la cible est émis (avant :
    // AndroidManifest.xml + Info.plist même pour `windows`).
    let _ = std::fs::create_dir_all(jb);
    if target == "macos" {
        bmob::write_gen(&jb.join("Info.plist"), &bgen::info_plist(m));
    }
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
        return 0; // abstention nommée : le .juvbuild/ de la cible est livré ici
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
/// `juv build <os> [dir]` — ou `juv build <os> --dir <p>`
/// (et `--dir=<p>`). Une option `--x` inconnue est une erreur
/// d'usage, jamais avalée comme nom de dossier.
pub fn build(args: &[String]) -> i32 {
    let mut target = "";
    let mut dir = PathBuf::from(".");
    let mut pos = 0u8;
    let mut it = args.iter().peekable();
    while let Some(a) = it.next() {
        if let Some(v) = a.strip_prefix("--dir=") {
            dir = PathBuf::from(v);
        } else if a == "--dir" {
            match it.next() {
                Some(v) => dir = PathBuf::from(v),
                None => {
                    eprintln!("{}", juv_rt::terr!("--dir expects a path", "--dir attend un chemin"));
                    return 2;
                }
            }
        } else if a.starts_with("--") {
            eprintln!("{}", juv_rt::terr!("unknown option '{a}'", "option inconnue '{a}'"));
            return 2;
        } else if pos == 0 {
            target = a;
            pos = 1;
        } else if pos == 1 {
            dir = PathBuf::from(a);
            pos = 2;
        } else {
            eprintln!("{}", juv_rt::terr!("unexpected argument '{a}'", "argument inattendu '{a}'"));
            return 2;
        }
    }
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
