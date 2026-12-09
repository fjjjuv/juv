//! `juv-setup.exe` — assistant d'installation Windows de Juv.
//! Embarque `juv.exe` (release) + LICENSE + docs ; installe sous
//! `%LOCALAPPDATA%\Programs\Juv`, ajoute au PATH utilisateur,
//! propose `juv ide` (icône+syntaxe dans les IDE détectés).

mod spath;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const JUV_EXE: &[u8] = include_bytes!("../../../target/release/juv.exe");
const LICENSE: &str = include_str!("../../../LICENSE");
const README: &str = include_str!("../../../README_FR.md");
const ICON: &[u8] = include_bytes!("../../../editors/vscode/icons/juv-icon.svg");

fn ask(prompt: &str) -> String {
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    std::io::stdin()
        .lock()
        .lines()
        .next()
        .unwrap_or_else(|| Ok(String::new()))
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn default_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Programs")
        .join("Juv")
}

fn banner() {
    println!("╔══════════════════════════════════════════════════╗");
    println!("║   Assistant d'installation — Juv {VERSION}             ║");
    println!("║   Langage · build multi-OS · zéro dépendance     ║");
    println!("╚══════════════════════════════════════════════════╝\n");
}

fn step_license() -> bool {
    println!("── Étape 1/4 : Licence ───────────────────────────\n");
    println!("{LICENSE}\n");
    matches!(
        ask("Acceptez-vous les termes de la licence ? [O/n] : ")
            .to_ascii_lowercase()
            .as_str(),
        "" | "o" | "oui" | "y" | "yes"
    )
}

fn step_dir() -> PathBuf {
    println!("\n── Étape 2/4 : Dossier d'installation ──────────────\n");
    let def = default_dir();
    let s = ask(&format!("Dossier [{}] : ", def.display()));
    if s.is_empty() { def } else { PathBuf::from(s) }
}

fn step_install(dir: &Path) -> Result<(), String> {
    println!("\n── Étape 3/4 : Installation ───────────────────────\n");
    std::fs::create_dir_all(dir).map_err(|e| format!("création : {e}"))?;
    let files: &[(&str, &[u8])] = &[
        ("juv.exe", JUV_EXE),
        ("LICENSE.txt", LICENSE.as_bytes()),
        ("LISEZMOI.md", README.as_bytes()),
        ("juv-icon.svg", ICON),
    ];
    for (name, data) in files {
        let p = dir.join(name);
        std::fs::write(&p, data).map_err(|e| format!("{}: {e}", p.display()))?;
        println!("  [ok] {}", p.display());
    }
    Ok(())
}

fn step_path(dir: &Path) {
    println!("\n── Étape 4/4 : PATH utilisateur ────────────────────\n");
    match spath::add_to_path(dir) {
        Ok(true) => println!("  [ok] {} ajouté au PATH", dir.display()),
        Ok(false) => println!("  [ok] déjà présent dans le PATH"),
        Err(e) => println!("  [avertissement] PATH non modifié : {e}\n  \
                            ajoutez {} à la main", dir.display()),
    }
}

fn main() {
    banner();
    if !step_license() {
        println!("\nLicence refusée — installation annulée.");
        std::process::exit(1);
    }
    let dir = step_dir();
    if let Err(e) = step_install(&dir) {
        eprintln!("\nÉchec de l'installation : {e}");
        std::process::exit(1);
    }
    step_path(&dir);
    let juv = dir.join("juv.exe");
    if ask("\nInstaller l'icône + coloration dans les IDE détectés ? [O/n] : ")
        .to_ascii_lowercase()
        .starts_with('n')
    {
    } else {
        let _ = std::process::Command::new(&juv).arg("ide").status();
    }
    println!("\n✔ Installation terminée — Juv {VERSION} est installé.");
    println!("  Ouvrez un NOUVEAU terminal puis tapez : juv");
    let _ = ask("\nAppuyez sur Entrée pour quitter…");
}
