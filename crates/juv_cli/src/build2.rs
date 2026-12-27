//! `juv dev` + embedded-payload runner — split from `build.rs`
//! (150-line cap).

use crate::{bman, pkg};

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
        // `main` absent du manifeste → "" → join("") = le dossier
        // (exists mais pas exécutable) : on exige un vrai fichier.
        .filter(|p| p.is_file())
        .or_else(|| {
            ["main.juv", "src/main.juv"]
                .iter()
                .map(|n| dir.join(n))
                .find(|p| p.is_file())
        })
        .unwrap_or_else(|| dir.join("main.juv"));
    crate::cmd::run(&[main.to_string_lossy().into_owned()])
}
