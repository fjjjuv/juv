//! M1.6 tests: dict `{k: v}`, `assert`, `s*n` repetition, overflow.

use juv_eval::{run_module, Session};
use juv_gsp::lower_module;

fn eval_str(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    // `none` does not echo at the REPL → render "none" explicitly
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}

fn runs_ok(src: &str) -> bool {
    let Ok(m) = juv_syntax::parse_source(src) else {
        return false;
    };
    let mut g = juv_gsp::Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).is_ok()
}

// ---- Dict ----

#[test]
fn dict_basics() {
    let mut s = Session::new();
    s.eval_source("mut d = {\"name\": \"juv\", \"age\": 1}\n").unwrap();
    assert_eq!(s.eval_source("d[\"name\"]\n").unwrap().unwrap(), "juv");
    s.eval_source("d[\"age\"] = 2\n").unwrap();
    s.eval_source("d[\"lang\"] = \"fr\"\n").unwrap();
    assert_eq!(s.eval_source("len(d)\n").unwrap().unwrap(), "3");
    assert_eq!(s.eval_source("d\n").unwrap().unwrap(), "{age: 2, lang: fr, name: juv}");
}

#[test]
fn dict_keys_sorted() {
    // BTreeMap → sorted keys, deterministic iteration.
    assert_eq!(eval_str("{\"b\": 1, \"a\": 2}.keys()"), "[a, b]");
    assert_eq!(eval_str("{\"b\": 1, \"a\": 2}.values()"), "[2, 1]");
    assert_eq!(
        eval_str("{\"b\": 1, \"a\": 2}.items()"),
        "[[a, 2], [b, 1]]"
    );
}

#[test]
fn dict_membership_and_access() {
    assert_eq!(eval_str("\"a\" in {\"a\": 1}"), "true");
    assert_eq!(eval_str("\"z\" in {\"a\": 1}"), "false");
    assert_eq!(eval_str("{\"a\": 1}.get(\"z\")"), "none");
    assert_eq!(eval_str("{\"a\": 1}.get(\"z\", -1)"), "-1");
    assert_eq!(eval_str("{\"a\": 1}.has(\"a\")"), "true");
    assert_eq!(eval_str("len({})"), "0");
}

#[test]
fn dict_key_types() {
    assert_eq!(eval_str("{1: \"un\", 2: \"deux\"}[2]"), "deux");
    assert_eq!(eval_str("{true: \"oui\"}[true]"), "oui");
    assert!(!runs_ok("d = {\"a\": 1}\nd[[1]] = 2")); // unhashable key
    assert!(!runs_ok("d = {\"a\": 1}\nprint(d[[1]])"));
    assert!(!runs_ok("print({\"a\": 1}[\"missing\"])")); // missing key
}

#[test]
fn dict_for_and_del() {
    let mut s = Session::new();
    s.eval_source("mut t = \"\"\nd = {\"b\": 1, \"a\": 2}\nfor k in d:\n    t += k\n")
        .unwrap();
    assert_eq!(s.eval_source("t\n").unwrap().unwrap(), "ab"); // sorted
    s.eval_source("d.del(\"a\")\n").unwrap();
    assert_eq!(s.eval_source("d.keys()\n").unwrap().unwrap(), "[b]");
    s.eval_source("for k, v in d.items():\n    t += str(v)\n").unwrap();
    assert_eq!(s.eval_source("t\n").unwrap().unwrap(), "ab1");
}

#[test]
fn dict_nested() {
    assert_eq!(
        eval_str("{\"users\": [{\"n\": \"a\"}, {\"n\": \"b\"}]}[\"users\"][1][\"n\"]"),
        "b"
    );
    assert_eq!(eval_str("{\"l\": [1,2,3]}[\"l\"][-1]"), "3");
}

// ---- assert ----

#[test]
fn assert_stmt() {
    assert!(runs_ok("assert 1 + 1 == 2\nassert true, \"ok\""));
    assert!(!runs_ok("assert false"));
    assert!(!runs_ok("assert 1 == 2, \"maths\""));
    assert!(!runs_ok("x = [1]\nassert len(x) == 2"));
}

// ---- Repetition ----

#[test]
fn repetition() {
    assert_eq!(eval_str("\"ab\" * 3"), "ababab");
    assert_eq!(eval_str("2 * \"xy\""), "xyxy");
    assert_eq!(eval_str("[0] * 4"), "[0, 0, 0, 0]");
    assert_eq!(eval_str("3 * [1, 2]"), "[1, 2, 1, 2, 1, 2]");
    assert_eq!(eval_str("\"x\" * 0"), "");
    assert_eq!(eval_str("\"x\" * -5"), "");
}

// ---- Overflow ----

#[test]
fn overflow_errors() {
    assert!(!runs_ok("print(2 ** 63)"));
    assert!(!runs_ok("print(9223372036854775807 + 1)"));
    assert!(!runs_ok("print(-9223372036854775807 - 2)"));
    assert!(!runs_ok("print(3037000500 * 3037000500)"));
    // Limites exactes OK
    assert_eq!(eval_str("9223372036854775807 - 1"), "9223372036854775806");
}

// ---- Cross dict/other ----

#[test]
fn dict_combined() {
    assert_eq!(eval_str("sorted({\"b\": 1, \"a\": 2}.keys())"), "[a, b]");
    assert!(runs_ok(
        "d = {}\nd[\"x\"] = [1, 2]\nd[\"x\"].push(3)\nassert d[\"x\"][-1] == 3"
    ));
}
