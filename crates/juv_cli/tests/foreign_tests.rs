//! E2E `foreign` (B8) : Juv déclare un symbole d'une lib C compilée
//! à la volée — marshalling dynamique (int/float/str/list<int>).
//! Sauté si aucun compilateur C n'est disponible.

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

fn cc() -> &'static str {
    for c in ["cc", "gcc", "clang"] {
        if Command::new(c)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return match c {
                "cc" => "cc",
                "gcc" => "gcc",
                _ => "clang",
            };
        }
    }
    "cc"
}

fn run(dir: &std::path::Path, args: &[&str]) -> (String, String, bool) {
    let o = Command::new(juv())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_foreign_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Lib de test : add2 (int), halfb (float bits), greet (char*),
/// count (buffer [len|data]), plus3 (ret int).
const TLIB: &str = r#"
#include <stdint.h>
#include <string.h>
int64_t add2(int64_t a, int64_t b) { return a + b; }
int64_t halfb(int64_t b) { double x; memcpy(&x, &b, 8); x /= 2.0; memcpy(&b, &x, 8); return b; }
const char* greet(void) { return "salut C"; }
int64_t count(int64_t p) { return ((int64_t*)p)[0]; }
int64_t first3(int64_t p, int64_t d) { return ((int64_t*)p)[1] + d; }
"#;

fn make_lib(d: &std::path::Path) -> String {
    std::fs::write(d.join("tlib.c"), TLIB).unwrap();
    let ext = if cfg!(windows) { "dll" } else { "so" };
    let out = d.join(format!("tlib.{ext}"));
    let st = Command::new(cc())
        .args(["-O2", "-shared", "-o"])
        .arg(&out)
        .arg(d.join("tlib.c"))
        .output()
        .unwrap();
    assert!(st.status.success(), "cc: {:?}", st);
    format!("tlib.{ext}")
}

/// Appels int/float/str/liste : résultats marshalisés correctement.
#[test]
fn foreign_calls_native_symbols() {
    if !have_cc() {
        return;
    }
    let d = dir("a");
    let lib = make_lib(&d);
    std::fs::write(
        d.join("f.juv"),
        format!(
            "foreign \"{lib}\": add2(a, b) -> int\n\
             foreign \"{lib}\": halfb(x) -> float\n\
             foreign \"{lib}\": greet() -> str\n\
             foreign \"{lib}\": count(p) -> int\n\
             foreign \"{lib}\": first3(p, d) -> int\n\
             print(add2(3, 4), halfb(7.0), greet())\n\
             print(count([5, 6, 7]), first3([10, 20, 30], 5))\n"
        ),
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "f.juv"]);
    assert!(ok, "run: {err}");
    // count([5,6,7]) → len 3 ; first3([10,20,30], 5) → p[1]+5 = 10+5
    assert_eq!(out, "7 3.5 salut C\n3 15\n");
    std::fs::remove_dir_all(&d).ok();
}

/// Erreurs propres : lib absente, symbole absent, arité fausse,
/// type non passable — messages en français, pas de crash.
#[test]
fn foreign_errors_are_clean() {
    if !have_cc() {
        return;
    }
    let d = dir("b");
    let lib = make_lib(&d);
    std::fs::write(
        d.join("nolib.juv"),
        "foreign \"absent.dll\": f(x) -> int\nprint(f(1))\n",
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "nolib.juv"]);
    assert!(!ok && err.contains("bibliothèque introuvable"), "{err}");

    std::fs::write(
        d.join("nosym.juv"),
        format!("foreign \"{lib}\": inexistant(x) -> int\nprint(1)\n"),
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "nosym.juv"]);
    assert!(!ok && err.contains("absent de"), "{err}");

    std::fs::write(
        d.join("arity.juv"),
        format!("foreign \"{lib}\": add2(a, b) -> int\nprint(add2(1))\n"),
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "arity.juv"]);
    assert!(!ok && err.contains("attendu 2 args"), "{err}");

    std::fs::write(
        d.join("badty.juv"),
        format!(
            "foreign \"{lib}\": add2(a, b) -> int\nprint(add2({{1: 2}}, 3))\n"
        ),
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "badty.juv"]);
    assert!(!ok && err.contains("non passable en FFI"), "{err}");
    std::fs::remove_dir_all(&d).ok();
}
