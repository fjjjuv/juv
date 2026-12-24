//! E2E — auto-crystal (sans `.gspdb` préalable) : les sigs
//! apprises à chaud cristallisent les fns HOT en arrière-plan.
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
    c.args(args)
        .current_dir(dir)
        .env("JUV_CG_DEBUG", "1")
        .env("JUV_LANG", "en")
        .env("JUV_CRYSTAL_HOT", "4");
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
        .join(format!("juv_cgen3_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Sans `.gspdb` : la boucle rend `fib` HOT → recristal à
/// chaud en arrière-plan (watcher armé par défaut).
#[test]
fn auto_crystal_without_gspdb() {
    if !have_cc() {
        return;
    }
    let d = dir("auto");
    std::fs::write(
        d.join("f.juv"),
        "def fib(n):\n    if n < 2: return n\n    return fib(n-1) + fib(n-2)\nfor i in range(12):\n    print(fib(15))\n",
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "f.juv"], &[("JUV_CRYSTAL_AUTO", "1")]);
    assert!(ok, "err: {err}");
    assert_eq!(out.lines().next().unwrap(), "610");
    assert!(
        err.contains("hot recrystal"),
        "pas de recristal à chaud : {err}"
    );
}

/// `JUV_CRYSTAL_AUTO=0` → pas de watcher, pas de recristal.
#[test]
fn auto_crystal_kill_switch() {
    if !have_cc() {
        return;
    }
    let d = dir("off");
    std::fs::write(
        d.join("f.juv"),
        "def fib(n):\n    if n < 2: return n\n    return fib(n-1) + fib(n-2)\nfor i in range(12):\n    print(fib(15))\n",
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "f.juv"], &[("JUV_CRYSTAL_AUTO", "0")]);
    assert!(ok, "err: {err}");
    assert_eq!(out.lines().next().unwrap(), "610");
    assert!(
        !err.contains("recrystal") && !err.contains("cristal"),
        "cristal inattendu : {err}"
    );
}

/// Sig inconnue APRÈS compile à chaud → `check_crystal` deopt
/// (la fn adoptée dans CRYSTAL est gatée) → repli interprété
/// propre (l'erreur métier `+` sur str remonte, pas de crash).
/// `spin(26)` laisse une marge ≫ tick watcher + gcc pour que
/// le recristal soit enregistré avant l'appel poly.
#[test]
fn auto_crystal_deopt() {
    if !have_cc() {
        return;
    }
    let d = dir("deopt");
    std::fs::write(
        d.join("f.juv"),
        "def f(x):\n    return x + 1\ndef spin(n):\n    if n < 2: return n\n    return spin(n-1) + spin(n-2)\nfor i in range(40):\n    f(i)\nspin(26)\nf(\"oops\")\nprint(\"ko\")\n",
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "f.juv"], &[("JUV_CRYSTAL_AUTO", "1")]);
    assert!(!ok, "devait échouer sur f(\"oops\")");
    assert!(err.contains("deopt") || err.contains("broken crystal"),
        "deopt absent : {err}");
    assert!(err.contains("Add") || err.contains("str"),
        "erreur métier attendue : {err}");
}
