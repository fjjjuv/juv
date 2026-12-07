//! X1-JS v4 — sémantique JS : `typeof` → `jstype` (noms JS, pas
//! les noms Juv de `type()`), `Number`/`parseFloat` → `jnum`
//! (invalide → NaN, jamais d'erreur), `Boolean(x)` → IfExp
//! truthy, `String` → `str`, `Array.isArray` → `type(x)=="list"`.
//! Écart connu : `typeof null` → "undefined" (Juv `none` couvre
//! null **et** undefined — impossible à distinguer).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs5_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.js` → contenu de `t.juv` (ou stderr si échec).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.js");
    std::fs::write(&f, src).unwrap();
    let o = Command::new(juv())
        .args(["ingest", f.to_str().unwrap()])
        .output()
        .unwrap();
    let j = f.with_extension("juv");
    let body = if j.exists() {
        std::fs::read_to_string(&j).unwrap()
    } else {
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    (o.status.code().unwrap_or(-1), body, j)
}

/// Conversions/`typeof` : émission correcte + parité node.
#[test]
fn js_v4_semantics() {
    let d = dir("sem");
    let (code, out, j) = ingest(
        &d,
        "console.log(typeof 1, typeof \"s\", typeof true, typeof {})\n\
         console.log(typeof undefined)\n\
         console.log(String(5), Number(\"4.5\"), Boolean(0), Boolean(\"\"))\n\
         console.log(Number(\"abc\"), Array.isArray([1]), Array.isArray({}))\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "jstype(1)",
        "jnum(\"4.5\")",
        "(true if 0 else false)",
        "type([1]) == \"list\"",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "number string boolean object\nundefined\n5 4.5 false false\nNaN true false\n",
        "sortie inattendue"
    );
}
