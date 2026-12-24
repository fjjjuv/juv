//! M1.7 tests: comprehensions, ternary, `is`/`is not`, `pass`,
//! chained comparisons, `at`/`input`.

use juv_eval::Session;

fn eval_str(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}

fn runs_ok(src: &str) -> bool {
    let Ok(m) = juv_syntax::parse_source(src) else {
        return false;
    };
    let mut g = juv_gsp::Graph::new();
    let root = juv_gsp::lower_module(&mut g, &m);
    juv_eval::run_module(&g, root).is_ok()
}

// ---- Comprehensions ----

#[test]
fn list_comp_basics() {
    assert_eq!(eval_str("[x * x for x in range(5)]"), "[0, 1, 4, 9, 16]");
    assert_eq!(eval_str("[x for x in range(7) if x % 2 == 0]"), "[0, 2, 4, 6]");
}

#[test]
fn list_comp_unpack_vars() {
    assert_eq!(
        eval_str("[i * 10 + v for i, v in enumerate([5, 6, 7])]"),
        "[5, 16, 27]"
    );
}

#[test]
fn dict_comp() {
    assert_eq!(
        eval_str("{k: k * k for k in range(4)}"),
        "{0: 0, 1: 1, 2: 4, 3: 9}"
    );
    // filter + duplicate key: last wins
    assert_eq!(eval_str("{x % 2: x for x in range(6)}"), "{0: 4, 1: 5}");
}

#[test]
fn comp_vars_dont_leak() {
    // The comprehension var must NOT clobber a global of the
    // same name (dedicated scope, Python 3 semantics).
    assert!(runs_ok(
        "x = 99\nl = [x * 2 for x in range(3)]\nassert x == 99, \"x clobbered\"\n"
    ));
}

// ---- Ternary ----

#[test]
fn ternary() {
    assert_eq!(eval_str("42 if 10 > 5 else 0"), "42");
    assert_eq!(eval_str("0 if false else 7"), "7");
    // assoc droite : `a if c1 else b if c2 else z`
    assert_eq!(eval_str("1 if false else 2 if true else 3"), "2");
}

// ---- Chained comparisons ----

#[test]
fn cmp_chain() {
    assert_eq!(eval_str("1 < 2 < 3"), "true");
    assert_eq!(eval_str("1 < 5 < 3"), "false");
    assert_eq!(eval_str("3 == 3 == 3"), "true");
    assert_eq!(eval_str("1 <= 1 < 2 <= 2"), "true");
    // arity != simple comparison
    assert_eq!(eval_str("3 > 2 > 1"), "true");
}

// ---- is / is not ----

#[test]
fn identity() {
    assert!(runs_ok(
        "l = [1, 2]\n\
         m = l\n\
         assert l is m\n\
         assert l is not [1, 2]\n\
         assert none is none\n\
         assert not (l is [1, 2])\n"
    ));
    // `is` on scalars = value equality
    assert_eq!(eval_str("5 is 5"), "true");
    assert_eq!(eval_str("5 is not 6"), "true");
}

// ---- pass / at / not in ----

#[test]
fn pass_stmt() {
    assert!(runs_ok("if true:\n    pass\nx = 1\nassert x == 1\n"));
    assert!(runs_ok("def f():\n    pass\nf()\n"));
}

#[test]
fn not_in() {
    assert_eq!(eval_str("9 not in [1, 2]"), "true");
    assert_eq!(eval_str("1 not in [1, 2]"), "false");
    assert_eq!(eval_str("'x' not in 'abc'"), "true");
}

#[test]
fn at_builtin() {
    assert_eq!(eval_str("at([10, 20], 0)"), "10");
    assert_eq!(eval_str("at([10, 20], 5)"), "none");
    assert_eq!(eval_str("at([10, 20], -1)"), "20");
    assert_eq!(eval_str("at({'a': 1}, 'a')"), "1");
    assert_eq!(eval_str("at({'a': 1}, 'zzz')"), "none");
    assert_eq!(eval_str("at('hey', 1)"), "e");
    assert_eq!(eval_str("at('hey', 9)"), "none");
}

// ---- Round-trip persistance des nouveaux kinds ----

#[test]
fn persist_roundtrip_new_kinds() {
    let src = "l = [x * 2 for x in range(4)]\n\
               d = {k: k for k in range(3)}\n\
               v = 1 if 0 < 1 < 2 else 9\n\
               pass\n";
    let m = juv_syntax::parse_source(src).unwrap();
    let mut g = juv_gsp::Graph::new();
    juv_gsp::lower_module(&mut g, &m);
    let txt = juv_gsp::persist::to_string(&g);
    let mut cursor = std::io::Cursor::new(txt.as_bytes());
    let g2 = juv_gsp::persist::load(&mut cursor).unwrap();
    assert_eq!(juv_gsp::persist::to_string(&g2), txt);
}
