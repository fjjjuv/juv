//! X1-JS (suite) — function-expressions/IIFE et desucrages
//! `while`/`do…while`/`for(;;)` — split from `ingest_js_tests.rs`
//! (150-line cap) ; helpers dupliqués (crate de test séparé).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.js` → contents of `t.juv` (or stderr on failure).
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

/// v14 : `function` en valeur d'objet + IIFE `(function(){})()`
/// (desugared via hoisted `def` — anonymous class `_O_`/`_I_`).
#[test]
fn js_expr_fn() {
    let d = dir("re");
    let (code, out, j) = ingest(
        &d,
        "let o = {m: function() { return 1 } }
         console.log(o.m())
         let x = (function() { return 7 })()
         console.log(x)
",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run failed: {:?}", r);
    assert_eq!(String::from_utf8_lossy(&r.stdout), "1
7
");
}

/// `while`/`do…while`/`for(;;)` non-canonical → desugarings.
#[test]
fn js_while_desugar() {
    let d = dir("w");
    let (code, out, j) = ingest(
        &d,
        "let i = 0\n\
         while (i < 3) { i += 1 }\n\
         do { i -= 1 } while (i > 0)\n\
         for (i = 3; i > 0; i = i - 1) { console.log(i) }\n\
         console.log(\"done\", i)\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    assert!(out.contains("while true:"), "do→while : {out}");
    assert!(out.contains("while (i > 0):"), "for→while : {out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&r.stdout), "3\n2\n1\ndone 0\n");
}
