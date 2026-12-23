//! M1.9 tests — suite : sugar tuples, return nu, list().

use juv_eval::Session;

fn eval_str(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}

fn run(src: &str) -> Result<(), String> {
    std::env::set_var("JUV_LANG", "en");
    let m = juv_syntax::parse_source(src).map_err(|e| e.msg.clone())?;
    let mut g = juv_gsp::Graph::new();
    let root = juv_gsp::lower_module(&mut g, &m);
    juv_eval::run_module(&g, root).map_err(|e| e.to_string())
}

fn runs_ok(src: &str) -> bool {
    run(src).is_ok()
}
// ---- sugar tuples ----

#[test]
fn tuple_sugar() {
    let mut s = Session::new();
    s.eval_source("x = 1, 2, 3\n").unwrap();
    s.eval_source("y = 9,\n").unwrap();
    assert_eq!(s.eval_source("x\n").unwrap().unwrap(), "[1, 2, 3]");
    assert_eq!(s.eval_source("(4, 5)\n").unwrap().unwrap(), "[4, 5]");
    assert_eq!(s.eval_source("y\n").unwrap().unwrap(), "[9]"); // 1-tuple
}

#[test]
fn tuple_swap() {
    assert!(runs_ok("a = 5\nb = 6\na, b = b, a\nassert a == 6 and b == 5\n"));
}

#[test]
fn return_tuple_unpack() {
    assert!(runs_ok(
        "def pair():\n    return 7, 8\np, q = pair()\nassert p + q == 15\n"
    ));
}

// ---- return nu + list() ----

#[test]
fn bare_return_and_list() {
    let mut s = Session::new();
    s.eval_source("def f():\n    return\n").unwrap();
    // `f()` → none: no REPL echo → None
    assert_eq!(
        s.eval_source("f()\n").unwrap().unwrap_or_else(|| "none".into()),
        "none"
    );
    assert_eq!(eval_str("list(\"abc\")"), "[a, b, c]");
    assert_eq!(eval_str("list({\"b\": 1, \"a\": 2})"), "[a, b]");
    assert_eq!(eval_str("l = [1, 2]\nm = list(l)\nm"), "[1, 2]");
}
