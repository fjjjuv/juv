//! Tests M1.5 — suite : builtins collections/strings, unpack, for.

use juv_eval::{run_module, Session};
use juv_gsp::lower_module;

/// Evaluates a Juv expression and returns its displayed value.
fn eval_str(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    s.eval_source("result\n").unwrap().unwrap()
}

/// True if the program runs without error (parse + run).
fn runs_ok(src: &str) -> bool {
    let Ok(m) = juv_syntax::parse_source(src) else {
        return false;
    };
    let mut g = juv_gsp::Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).is_ok()
}
// ---- Nouveaux builtins ----

#[test]
fn collection_fns() {
    assert_eq!(eval_str("sorted([3,1,2])"), "[1, 2, 3]");
    assert_eq!(eval_str("sorted([2.5,1])"), "[1, 2.5]");
    assert_eq!(eval_str("sorted([\"b\",\"a\"])"), "[a, b]");
    assert_eq!(eval_str("enumerate([\"x\",\"y\"])"), "[[0, x], [1, y]]");
    assert_eq!(eval_str("enumerate([\"x\"], 5)"), "[[5, x]]");
    assert_eq!(eval_str("zip([1,2],[\"a\",\"b\"])"), "[[1, a], [2, b]]");
    assert_eq!(eval_str("zip([1,2,3],[\"a\"])"), "[[1, a]]");
}

#[test]
fn string_fns() {
    assert_eq!(eval_str("split(\"a b  c\")"), "[a, b, c]");
    assert_eq!(eval_str("split(\"a-b-c\", \"-\")"), "[a, b, c]");
    assert_eq!(eval_str("strip(\"  hi  \")"), "hi");
    assert_eq!(eval_str("replace(\"aaa\", \"a\", \"b\")"), "bbb");
    assert_eq!(eval_str("startswith(\"hello\", \"he\")"), "true");
    assert_eq!(eval_str("endswith(\"hello\", \"lo\")"), "true");
    // Method sugar on the new builtins
    assert_eq!(eval_str("\"hello\".startswith(\"he\")"), "true");
}

// ---- Combinaisons ----

// ---- Unpacking ----

#[test]
fn unpack_assign() {
    let mut s = Session::new();
    s.eval_source("a, b = [1, 2]\n").unwrap();
    assert_eq!(s.eval_source("a + b\n").unwrap().unwrap(), "3");
    s.eval_source("a, b = [b, a]\n").unwrap(); // swap idiom Juv
    assert_eq!(s.eval_source("a\n").unwrap().unwrap(), "2");
    assert_eq!(s.eval_source("b\n").unwrap().unwrap(), "1");
}

#[test]
fn unpack_errors() {
    // bad length / non-list → clean errors
    assert!(!runs_ok("a, b = [1, 2, 3]\nprint(a)"));
    assert!(!runs_ok("a, b = 5\nprint(a)"));
}

#[test]
fn for_unpacking() {
    let mut s = Session::new();
    s.eval_source("mut t = 0\nfor i, v in enumerate([10,20,30]):\n    t += i * v\n")
        .unwrap();
    assert_eq!(s.eval_source("t\n").unwrap().unwrap(), "80"); // 0*10+1*20+2*30
    // loop vars persist after the loop
    assert_eq!(s.eval_source("i\n").unwrap().unwrap(), "2");
    assert_eq!(s.eval_source("v\n").unwrap().unwrap(), "30");
}

#[test]
fn not_in_precedence() {
    // `not x in l` = `not (x in l)` — pas `(not x) in l`
    assert_eq!(eval_str("not 1 in [1,2]"), "false");
    assert_eq!(eval_str("not 5 in [1,2]"), "true");
    assert_eq!(eval_str("not (1 in [1,2]) == false"), "true");
    assert_eq!(eval_str("not not 1 == 1"), "true");
}

#[test]
fn combined() {
    assert_eq!(eval_str("sorted([5,3,8,1])[1:3]"), "[3, 5]");
    assert_eq!(eval_str("len(split(\"a b c\")[0:2])"), "2");
    // Comprehensions exist (M1.7) — check they run.
    assert!(runs_ok("print([x for x in []])"));
    assert_eq!(eval_str("[x for x in []]"), "[]");
}
