//! `juv test [dir]` — runs the golden tests: each `*.juv` is
//! launched via `juv trace` and its output compared to `*.expected`.
//! I-6 "to test = to type": each test run records the
//! real signatures into `<f>.gspdb` — the crystal grows with
//! each pass (and the next `run` compiles to native).

use std::path::PathBuf;
use std::process::Command;

/// Walks the golden dir (default: `tests/golden` relative to cwd,
/// or next to the executable).
pub fn test(dir: Option<&String>) -> i32 {
    let dir = dir
        .map(PathBuf::from)
        .or_else(find_golden_dir)
        .unwrap_or_else(|| PathBuf::from("tests/golden"));
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("juv"));
    let (mut ok, mut ko) = (0u32, 0u32);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("{}: {}", crate::lang::t("directory not found", "dossier introuvable"), dir.display());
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
            eprintln!("SKIP {name} {}", crate::lang::t("(no .expected)", "(pas de .expected)"));
            continue;
        };
        // `.expected` are written in English — pin the child's
        // language so the comparison ignores `juv lang` config.
        let out = Command::new(&exe)
            .arg("trace")
            .arg(&path)
            .env("JUV_LANG", "en")
            .output();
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

/// Searches tests/golden walking up from cwd then the manifest dir.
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
