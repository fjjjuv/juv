//! v3 tests: break/continue, method calls, GSP persistence,
//! recursion limit, aggregation builtins.

use juv_eval::{run_module, Session};
use juv_gsp::{lower_module, persist, Graph};
use juv_syntax::parse_source;

fn run(src: &str) -> Result<(), String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).map_err(|e| e.to_string())?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).map_err(|e| e.to_string())
}

#[test]
fn break_exits_loop() {
    run("mut i = 0\nwhile true:\n    i = i + 1\n    if i == 5:\n        break\nprint(i)\n")
        .unwrap();
}

#[test]
fn continue_skips() {
    run("for i in range(5):\n    if i == 2:\n        continue\n    print(i)\n").unwrap();
}

#[test]
fn break_in_for() {
    run("for i in range(10):\n    if i == 3:\n        break\nprint(i)\n").unwrap();
}

#[test]
fn break_outside_loop_errors() {
    let e = run("def f():\n    break\nf()\n").unwrap_err();
    assert!(e.contains("outside loop"));
}

#[test]
fn method_call_sugar() {
    run("mut xs = [1]\nxs.push(2)\nxs.push(3)\nprint(xs)\n").unwrap();
}

#[test]
fn method_chain_like() {
    run("s = \"abc\"\nprint(s.upper())\n").unwrap();
}

#[test]
fn persistence_roundtrip() {
    let src = "def f(x):\n    return x * 2\nprint(f(21))\n";
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    let txt = persist::to_string(&g);
    let mut cursor = std::io::Cursor::new(txt);
    let g2 = persist::load(&mut cursor).unwrap();
    assert_eq!(g.len(), g2.len());
    // The reloaded graph runs the same
    let m2 = parse_source("print(1)\n").unwrap();
    let mut g3 = g2;
    let root = lower_module(&mut g3, &m2);
    run_module(&g3, root).unwrap();
}

#[test]
fn session_save_load() {
    let mut s = Session::new();
    s.eval_source("def double(x):\n    return x + x\n").unwrap();
    let path = std::env::temp_dir().join("juv_session_test.juvg");
    s.save_graph(path.to_str().unwrap()).unwrap();
    let mut s2 = Session::new();
    s2.load_graph(path.to_str().unwrap()).unwrap();
    assert_eq!(s.graph().len(), s2.graph().len());
    s2.eval_source("print(double(21))\n").unwrap();
}

#[test]
fn deep_recursion_caught_not_crashed() {
    // Without the guard this would be a stack overflow → crash.
    // NON-tail recursion: a tail call is now
    // optimized (C6 TCO) and would legitimately loop forever,
    // comme `while true:` — la garde ne s'y applique plus.
    let e = run("def f(n):\n    return 1 + f(n + 1)\nf(0)\n").unwrap_err();
    assert!(e.contains("recursion"), "error: {e}");
}

#[test]
fn aggregates() {
    run("print(sum([1,2,3]), min([3,1,2]), max(range(5)))\n").unwrap();
    run("print(reverse([1,2]), join([\"a\",\"b\"], \"-\"))\n").unwrap();
}

#[test]
fn multiline_with_method() {
    run("mut xs = [3, 1]\nxs.push(\n    2,\n)\nprint(xs)\n").unwrap();
}
