//! Ingest Python — cas ajoutés post-X1 (`ingest_tests.rs`
//! reste la suite maison de base ; ici les correctifs N-numérotés).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ing2_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest f.py` → contenu de `f.juv` (ou stderr si refus).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String) {
    let f = dir.join("t.py");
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
    (o.status.code().unwrap_or(-1), body)
}

/// N34 — `nonlocal` reste `nonlocal` : avant, l'ingest émettait
/// `global` → la closure écrivait dans le scope module, résultat
/// faux SANS erreur (dernier bug silencieux du rapport 0.2.4).
#[test]
fn nonlocal_stays_nonlocal() {
    let d = dir("nonlocal");
    let (code, out) = ingest(
        &d,
        "def outer():\n\
         \x20   total = 0\n\
         \x20   def inner():\n\
         \x20       nonlocal total\n\
         \x20       total += 1\n\
         \x20   inner()\n\
         \x20   return total\n\
         print(outer())\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    assert!(out.contains("nonlocal total"), "want nonlocal:\n{out}");
    assert!(!out.contains("global total"), "global leaked:\n{out}");
}

/// N67 — clé float littérale `{1.5: "x"}` : Python l'accepte, juv
/// refuse au RUNTIME (« clé non hachable ») → refus à l'ingest.
#[test]
fn float_dict_key_refused() {
    let d = dir("fkey");
    let (code, out) = ingest(&d, "d = {1.5: \"x\"}\nprint(d)\n");
    assert_eq!(code, 2, "should refuse: {out}");
    // clé float entière = clé int équivalente → acceptée
    let (code, out) = ingest(&d, "d = {1.0: \"x\", 2: \"y\"}\nprint(d)\n");
    assert_eq!(code, 0, "int-valued float key ok: {out}");
    assert!(out.contains("{1: \"x\""), "{out}");
}

/// N66 — `d.keys()/items()/values()` : dict juv = ordre trié, pas
/// insertion → warning stderr honnête (la conversion reste émise).
#[test]
fn dict_iteration_warns_sorted_order() {
    let d = dir("dictiter");
    let f = d.join("t.py");
    std::fs::write(&f, "d = {\"b\": 1, \"a\": 2}\nfor k in d.keys():\n    print(k)\n").unwrap();
    let o = Command::new(juv())
        .args(["ingest", f.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(o.status.success(), "ingest failed");
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("sorted") || err.contains("triée"),
        "no sorted-order warning:\n{err}"
    );
}
