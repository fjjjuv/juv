//! Traces M4-v0 (I-6): observed signatures → candidates for
//! cristallisation (monomorphe = gazeux → cristal).
//!
//! The registry is GLOBAL (like real execution) → a single
//! sequential test to avoid races between cases.

use juv_eval::{run_module, set_tracing, Session};
use juv_gsp::{lower_module, Graph};

fn run_src(src: &str) {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let m = juv_syntax::parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).unwrap();
}

#[test]
fn traces_end_to_end() {
    // Inactive → nothing recorded
    set_tracing(false);
    run_src("def f(x):\n    return x\nf(1)");
    assert_eq!(juv_eval::dump_traces(), "traces inactives");

    // Monomorphic → candidate for crystallization
    set_tracing(true);
    run_src("def f(x):\n    return x\nf(1)\nf(2)");
    let d = juv_eval::dump_traces();
    assert!(d.contains("f — 1 sig: int"), "dump: {d}");
    assert!(d.contains("1 monomorphic"));

    // Polymorphe → non cristallisable tel quel
    run_src("def p(x):\n    return x\np(1)\np(\"a\")");
    let d = juv_eval::dump_traces();
    assert!(d.contains("p — 2 sig:"), "dump: {d}");

    // Session (REPL) — same registry
    let mut s = Session::new();
    s.eval_source("def g(x):\n    return x * 2\ng(3)").unwrap();
    let d = juv_eval::dump_traces();
    assert!(d.contains("g — 1 sig: int"), "dump: {d}");

    set_tracing(false);

    // ---------- Graduation (C9 douce) ----------
    // Trace → .juvtraces → cristal : signature connue OK, inconnue
    // → interpreted deopt + re-trace (the fn becomes polymorphic).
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
    // unknown signature → soft deopt: "x"+"y" interpreted = "xy",
    // the program does NOT break and the crystal trace widens.
    let m = juv_syntax::parse_source("def add(a, b):\n    return a + b\nadd(\"x\", \"y\")").unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).expect("soft deopt: the call must pass");
    let cm = juv_eval::crystal_map();
    assert_eq!(
        cm.get("add").map(|s| s.len()),
        Some(2),
        "re-crystal: 'add' should have absorbed the str,str sig"
    );
    // after deopt, the fn is no longer monomorphic → no more deopt
    run_src("def add(a, b):\n    return a + b\nadd(\"p\", \"q\")");
    juv_eval::clear_crystal();
}
