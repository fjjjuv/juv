//! Traces M4-v0 (I-6) : signatures observées → candidates à la
//! cristallisation (monomorphe = gazeux → cristal).
//!
//! Le registre est GLOBAL (comme l'exécution réelle) → un seul test
//! séquentiel pour éviter les courses entre cas.

use juv_eval::{run_module, set_tracing, Session};
use juv_gsp::{lower_module, Graph};

fn run_src(src: &str) {
    let m = juv_syntax::parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).unwrap();
}

#[test]
fn traces_end_to_end() {
    // Inactif → rien enregistré
    set_tracing(false);
    run_src("def f(x):\n    return x\nf(1)");
    assert_eq!(juv_eval::dump_traces(), "traces inactives");

    // Monomorphe → candidate à la cristallisation
    set_tracing(true);
    run_src("def f(x):\n    return x\nf(1)\nf(2)");
    let d = juv_eval::dump_traces();
    assert!(d.contains("f — 1 sig: int"), "dump: {d}");
    assert!(d.contains("1 monomorphes"));

    // Polymorphe → non cristallisable tel quel
    run_src("def p(x):\n    return x\np(1)\np(\"a\")");
    let d = juv_eval::dump_traces();
    assert!(d.contains("p — 2 sig:"), "dump: {d}");

    // Session (REPL) — même registre
    let mut s = Session::new();
    s.eval_source("def g(x):\n    return x * 2\ng(3)").unwrap();
    let d = juv_eval::dump_traces();
    assert!(d.contains("g — 1 sig: int"), "dump: {d}");

    set_tracing(false);

    // ---------- Graduation (C9) ----------
    // Trace → .juvtraces → cristal : signature connue OK, inconnue KO.
    let dir = std::env::temp_dir().join(format!("juv_crystal_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let tp = dir.join("t.juvtraces");
    set_tracing(true);
    run_src("def add(a, b):\n    return a + b\nadd(1, 2)");
    juv_eval::save_traces(&tp).unwrap();
    set_tracing(false);
    assert!(tp.exists());
    juv_eval::load_crystal(&tp).unwrap();

    // appel conforme → OK
    run_src("def add(a, b):\n    return a + b\nadd(3, 4)");
    // appel avec signature inconnue → cristal brisé
    let m = juv_syntax::parse_source("def add(a, b):\n    return a + b\nadd(\"x\", \"y\")").unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    let r = run_module(&g, root);
    assert!(r.is_err());
    assert!(r.unwrap_err().to_string().contains("cristal brisé"));
    juv_eval::clear_crystal();
}
