//! E2E — string builders natifs : `t = t + s` en boucle native
//! allouait via `juv_scat` SANS libération → O(n²) mémoire
//! (200k iters ≈ 20 Go → OOM → segfault). Les vars non-aliasées
//! utilisent désormais `juv_sapp`/`juv_srst` (O(len)).
//! Skipped if no C compiler is available.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn have_cc() -> bool {
    ["cc", "gcc", "clang"].iter().any(|cc| {
        Command::new(cc)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn run(dir: &std::path::Path, args: &[&str], envs: &[(&str, &str)]) -> (String, String, bool) {
    let mut c = Command::new(juv());
    c.args(args).current_dir(dir).env("JUV_LANG", "en");
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_cgen4_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Le bug : `t = t + "y"` ×200k en `juv_main` natif = ~20 Go de
/// buffers scat → segfault. Avec builder : un seul buffer ~400 Ko.
#[test]
fn builder_main_loop_no_oom() {
    if !have_cc() {
        return;
    }
    let d = dir("main");
    std::fs::write(
        d.join("f.juv"),
        "t = \"\"\ns = \"\"\nfor i in range(200000):\n    t = t + \"ab\"\n    s = s + str(i % 10)\nprint(len(t))\nprint(len(s))\n",
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "--crystal", "f.juv"], &[]);
    assert!(ok, "crash/erreur : {err}");
    assert_eq!(out, "400000\n200000\n", "out: {out}");
    assert!(err.contains("crystal") || err.contains("cristal") || ok);
}

/// `t = t + t` — self-append (q pointe dans le buffer) doit
/// rester correct (memmove + offset).
#[test]
fn builder_self_append() {
    if !have_cc() {
        return;
    }
    let d = dir("self");
    std::fs::write(
        d.join("f.juv"),
        "t = \"ab\"\nt = t + t\nprint(t)\nt = \"x\"\nfor i in range(3):\n    t = t + t\nprint(len(t))\n",
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "--crystal", "f.juv"], &[]);
    assert!(ok, "err: {err}");
    assert_eq!(out, "abab\n8\n", "out: {out}");
}

/// `u = t` AVANT `t = t + "y"` → u doit garder l'ancienne valeur
/// (immutabilité — t refusé comme builder, chemin scat classique).
#[test]
fn alias_preserved() {
    if !have_cc() {
        return;
    }
    let d = dir("alias");
    std::fs::write(
        d.join("f.juv"),
        "t = \"x\"\nu = t\nt = t + \"y\"\nprint(u)\nprint(t)\n",
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "--crystal", "f.juv"], &[]);
    assert!(ok, "err: {err}");
    assert_eq!(out, "x\nxy\n", "out: {out}");
}

/// Builder dans une fn hot-compilée : `s` interne reste builder
/// (`len(s)` consomme, `return len(s)` retourne un int).
#[test]
fn builder_fn_native() {
    if !have_cc() {
        return;
    }
    let d = dir("fn");
    std::fs::write(
        d.join("f.juv"),
        "def grow(n):\n    s = \"a\"\n    for i in range(n):\n        s = s + \"b\"\n    return len(s)\nfor i in range(30):\n    r = grow(5000)\nprint(r)\n",
    )
    .unwrap();
    let (out, err, ok) =
        run(&d, &["run", "f.juv"], &[("JUV_CRYSTAL_AUTO", "1"), ("JUV_CRYSTAL_HOT", "4")]);
    assert!(ok, "err: {err}");
    assert_eq!(out.trim(), "5001", "out: {out}");
}

/// `d["k"] = s` → s échappe dans le dict → chemin scat —
/// résultat identique (couverture, pas de builder forcé).
#[test]
fn dict_store_escape() {
    if !have_cc() {
        return;
    }
    let d = dir("dict");
    std::fs::write(
        d.join("f.juv"),
        "d = {\"k\": \"v\"}\ns = \"\"\nfor i in range(5):\n    s = s + \"ab\"\nd[\"k\"] = s\nprint(d[\"k\"])\nprint(len(s))\n",
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "--crystal", "f.juv"], &[]);
    assert!(ok, "err: {err}");
    assert_eq!(out, "ababababab\n10\n", "out: {out}");
}
