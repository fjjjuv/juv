//! `juv test [dir]` — exécute les golden tests : chaque `*.juv` est
//! lancé via `juv trace` et sa sortie comparée à `*.expected`.
//! I-6 « tester = typer » : chaque exécution de test enregistre les
//! signatures réelles dans `<f>.gspdb` — le cristal s'enrichit à
//! chaque passage (et le `run` suivant compile en natif).

use std::path::PathBuf;
use std::process::Command;

/// Parcourt le dossier golden (défaut : `tests/golden` relatif au cwd,
/// ou à côté de l'exécutable).
pub fn test(dir: Option<&String>) -> i32 {
    let dir = dir
        .map(PathBuf::from)
        .or_else(find_golden_dir)
        .unwrap_or_else(|| PathBuf::from("tests/golden"));
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("juv"));
    let (mut ok, mut ko) = (0u32, 0u32);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("{}: {}", crate::lang::t("dossier introuvable", "directory not found"), dir.display());
        return 2;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("juv") {
            continue;
        }
        let name = path.display().to_string();
        let exp_path = path.with_extension("expected");
        let Ok(expected) = std::fs::read_to_string(&exp_path) else {
            eprintln!("SKIP {name} {}", crate::lang::t("(pas de .expected)", "(no .expected)"));
            continue;
        };
        let out = Command::new(&exe).arg("trace").arg(&path).output();
        let passed = out
            .map(|o| {
                String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n")
                    == expected.replace("\r\n", "\n")
                    && o.status.success()
            })
            .unwrap_or(false);
        if passed {
            println!("PASS {name}");
            ok += 1;
        } else {
            println!("FAIL {name}");
            ko += 1;
        }
    }
    println!("{}", crate::lang::t(&format!("{ok} passés, {ko} échoués"), &format!("{ok} passed, {ko} failed")));
    if ko == 0 { 0 } else { 1 }
}

/// Cherche tests/golden remontant depuis le cwd puis le manifest dir.
fn find_golden_dir() -> Option<PathBuf> {
    let mut p = std::env::current_dir().ok()?;
    loop {
        let cand = p.join("tests/golden");
        if cand.is_dir() {
            return Some(cand);
        }
        if !p.pop() {
            return None;
        }
    }
}
