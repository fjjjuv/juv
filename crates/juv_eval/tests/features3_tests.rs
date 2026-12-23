//! Tests M1.5 : slices, `in`/`not in`, `**`, `//`, `+=`, builtins
//! collections/strings.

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

// ---- Slices ----

#[test]
fn slice_basics() {
    assert_eq!(eval_str("[10,20,30,40,50][1:3]"), "[20, 30]");
    assert_eq!(eval_str("[10,20,30,40,50][:2]"), "[10, 20]");
    assert_eq!(eval_str("[10,20,30,40,50][3:]"), "[40, 50]");
    assert_eq!(eval_str("[10,20,30,40,50][:]"), "[10, 20, 30, 40, 50]");
}

#[test]
fn slice_negatives() {
    assert_eq!(eval_str("[10,20,30,40,50][-2:]"), "[40, 50]");
    assert_eq!(eval_str("[10,20,30,40,50][:-2]"), "[10, 20, 30]");
    assert_eq!(eval_str("[10,20,30,40,50][-100:]"), "[10, 20, 30, 40, 50]");
}

#[test]
fn slice_step() {
    assert_eq!(eval_str("[10,20,30,40,50][::2]"), "[10, 30, 50]");
    assert_eq!(eval_str("[10,20,30,40,50][::-1]"), "[50, 40, 30, 20, 10]");
    assert_eq!(eval_str("[10,20,30,40,50][4:1:-1]"), "[50, 40, 30]");
    // Cas subtil : borne explicite -1 ≠ borne omise
    assert_eq!(eval_str("[10,20,30,40,50][5:-1:-1]"), "[]");
    assert_eq!(eval_str("[10,20,30,40,50][4::-2]"), "[50, 30, 10]");
}

#[test]
fn slice_strings() {
    assert_eq!(eval_str("\"hello\"[1:4]"), "ell");
    assert_eq!(eval_str("\"hello\"[::-1]"), "olleh");
    assert_eq!(eval_str("\"hello\"[:0]"), "");
}

#[test]
fn slice_errors() {
    assert!(!runs_ok("l = [1,2]\nprint(l[::0])")); // pas nul
    assert!(!runs_ok("print(5[1:2])"));          // not sliceable
}

// ---- in / not in ----

#[test]
fn membership() {
    assert_eq!(eval_str("30 in [10,20,30]"), "true");
    assert_eq!(eval_str("99 in [10,20,30]"), "false");
    assert_eq!(eval_str("99 not in [10,20,30]"), "true");
    assert_eq!(eval_str("30 not in [10,20,30]"), "false");
    assert_eq!(eval_str("\"ell\" in \"hello\""), "true");
    assert_eq!(eval_str("\"z\" in \"hello\""), "false");
    assert_eq!(eval_str("[1,2] in [[0],[1,2]]"), "true");
}

#[test]
fn membership_in_cond() {
    assert!(runs_ok(
        "l = [1,2,3]\nif 2 in l:\n    print(\"oui\")\nelse:\n    print(\"non\")"
    ));
}

// ---- ** et // ----

#[test]
fn pow_ops() {
    assert_eq!(eval_str("2 ** 10"), "1024");
    assert_eq!(eval_str("2 ** 0"), "1");
    assert_eq!(eval_str("2 ** -1"), "0.5");
    assert_eq!(eval_str("2 ** 3 ** 2"), "512"); // right associative
    assert_eq!(eval_str("-2 ** 2"), "-4");      // -(2**2)
    assert_eq!(eval_str("2.0 ** 0.5"), "1.4142135623730951");
}

#[test]
fn floordiv_ops() {
    assert_eq!(eval_str("7 // 2"), "3");
    assert_eq!(eval_str("-7 // 2"), "-4"); // floor, pas troncature
    assert_eq!(eval_str("7 // -2"), "-4");
    assert_eq!(eval_str("7.0 // 2.0"), "3.0");
    assert!(!runs_ok("print(7 // 0)")); // div by zero
}

// ---- Compound assignments ----

#[test]
fn aug_assign() {
    let mut s = Session::new();
    s.eval_source("mut x = 5\nx += 3\nx *= 2\nx -= 1\nx //= 2\n").unwrap();
    assert_eq!(s.eval_source("x\n").unwrap().unwrap(), "7");
    s.eval_source("x **= 3\n").unwrap();
    assert_eq!(s.eval_source("x\n").unwrap().unwrap(), "343");
    s.eval_source("mut l = [1,2]\nl[0] += 10\n").unwrap();
    assert_eq!(s.eval_source("l\n").unwrap().unwrap(), "[11, 2]");
    s.eval_source("mut t = \"a\"\nt += \"b\"\n").unwrap();
    assert_eq!(s.eval_source("t\n").unwrap().unwrap(), "ab");
}

