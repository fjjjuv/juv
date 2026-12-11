//! Régression `juv ide` : l'installation ne doit JAMAIS écrire
//! `workbench.iconTheme` (le thème « juv-icons » ne couvrait que
//! `.juv` et masquait toutes les autres icônes de langage) ;
//! `juv ide --remove` nettoie le reliquat des versions précédentes
//! sans toucher aux autres réglages ni aux autres thèmes.

use std::path::{Path, PathBuf};
use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

/// HOME/APPDATA factices + settings.json préparé → (tmp, settings).
fn fake_env(settings: &str) -> (PathBuf, PathBuf) {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp =
        std::env::temp_dir().join(format!("juv-ide-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&tmp);
    let home = tmp.join("home");
    std::fs::create_dir_all(home.join(".vscode/extensions/fjjjuv.juv-language-0.1.0"))
        .unwrap();
    let udir = tmp.join("appdata/Code/User");
    std::fs::create_dir_all(&udir).unwrap();
    let sp = udir.join("settings.json");
    std::fs::write(&sp, settings).unwrap();
    (tmp, sp)
}

fn run_ide(tmp: &Path, remove: bool) -> bool {
    let mut c = Command::new(juv());
    c.arg("ide")
        .env("USERPROFILE", tmp.join("home"))
        .env("HOME", tmp.join("home"))
        .env("APPDATA", tmp.join("appdata"));
    if remove {
        c.arg("--remove");
    }
    c.output().unwrap().status.success()
}

#[test]
fn ide_install_never_writes_icon_theme() {
    let (tmp, sp) = fake_env("{\n  \"editor.fontSize\": 14\n}");
    assert!(run_ide(&tmp, false));
    let s = std::fs::read_to_string(&sp).unwrap();
    assert_eq!(s, "{\n  \"editor.fontSize\": 14\n}", "settings modifié: {s}");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn ide_remove_cleans_legacy_juv_icons() {
    let (tmp, sp) = fake_env(
        "{\n  \"editor.fontSize\": 14,\n  \
         \"workbench.iconTheme\": \"juv-icons\",\n  \
         \"files.autoSave\": \"off\"\n}",
    );
    let ext = tmp.join("home/.vscode/extensions/fjjjuv.juv-language-0.1.0");
    assert!(run_ide(&tmp, true));
    assert!(!ext.exists(), "dossier d'extension non retiré");
    let s = std::fs::read_to_string(&sp).unwrap();
    assert!(!s.contains("iconTheme"), "reliquat iconTheme: {s}");
    assert!(s.contains("editor.fontSize") && s.contains("files.autoSave"));
    assert!(!s.contains(",,") && !s.contains("{,") && !s.contains(",}"));
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn ide_remove_keeps_other_theme() {
    let (tmp, sp) = fake_env("{ \"workbench.iconTheme\": \"vs-minimal\" }");
    assert!(run_ide(&tmp, true));
    let s = std::fs::read_to_string(&sp).unwrap();
    assert!(s.contains("\"vs-minimal\""), "thème utilisateur perdu: {s}");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn ide_install_purges_older_versions() {
    let (tmp, _sp) = fake_env("{\n  \"editor.fontSize\": 14\n}");
    let old = tmp.join("home/.vscode/extensions/fjjjuv.juv-language-0.1.0");
    assert!(run_ide(&tmp, false));
    assert!(!old.exists(), "ancienne version non purgée");
    let exts = std::fs::read_dir(tmp.join("home/.vscode/extensions"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|s| s.starts_with("fjjjuv.juv-language-"))
        })
        .count();
    assert_eq!(exts, 1, "une seule extension Juv attendue");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn ide_remove_cleans_last_entry() {
    let (tmp, sp) = fake_env(
        "{\n  \"editor.fontSize\": 14,\n  \"workbench.iconTheme\": \"juv-icons\"\n}",
    );
    assert!(run_ide(&tmp, true));
    let s = std::fs::read_to_string(&sp).unwrap();
    assert!(!s.contains("iconTheme"), "reliquat: {s}");
    assert!(!s.contains(",}"), "virgule traînante cassée: {s}");
    assert!(s.contains("editor.fontSize"));
    let _ = std::fs::remove_dir_all(&tmp);
}
