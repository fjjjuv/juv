//! `expr?` (propagation none) + masquage des builtins par `def`.
use juv_eval::{run_module, Session};
use juv_gsp::{lower_module, persist, Graph};
use juv_syntax::parse_source;

fn evals(src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src).ok()?
}
fn evals_in(s: &mut Session, src: &str) -> Option<String> {
    std::env::set_var("JUV_LANG", "en");
    s.eval_source(src).unwrap()
}

#[test]
fn question_propagates_none() {
    let mut s = Session::new();
    evals_in(&mut s, "def f(l):\n    x = at(l, 0)?\n    x * 2\n");
    assert_eq!(evals_in(&mut s, "f([7])").unwrap(), "14");
    assert!(evals_in(&mut s, "f([])").is_none());
}

#[test]
fn question_passes_value() {
    assert_eq!(evals("5?\n").unwrap(), "5");
}

#[test]
fn question_traverses_except() {
    let mut s = Session::new();
    evals_in(&mut s, "def f():\n    try:\n        x = none?\n    except e:\n        return \"nope\"\n");
    assert!(evals_in(&mut s, "f()").is_none());
}

#[test]
fn question_runs_finally() {
    let mut s = Session::new();
    evals_in(&mut s, "def f():\n    try:\n        x = none?\n    finally:\n        print(\"fin\")\n");
    assert!(evals_in(&mut s, "f()").is_none());
}

#[test]
fn question_toplevel_errors() {
    std::env::set_var("JUV_LANG", "en");
    let e = Session::new().eval_source("x = none?\n").unwrap_err();
    assert!(e.contains("outside function"));
}

#[test]
fn question_in_lambda() {
    let mut s = Session::new();
    evals_in(&mut s, "f = lambda x: x?\n");
    assert!(evals_in(&mut s, "f(none)").is_none());
    assert_eq!(evals_in(&mut s, "f(3)").unwrap(), "3");
}

#[test]
fn question_in_method() {
    let mut s = Session::new();
    evals_in(&mut s, "class C:\n    def get(self, l):\n        at(l, 0)?\n");
    assert_eq!(evals_in(&mut s, "C().get([9])").unwrap(), "9");
    assert!(evals_in(&mut s, "C().get([])").is_none());
}

#[test]
fn def_shadows_builtin() {
    let mut s = Session::new();
    evals_in(&mut s, "def find(d, k):\n    d[k]\n");
    assert_eq!(evals_in(&mut s, "find({\"a\": 1}, \"a\")").unwrap(), "1");
}

#[test]
fn builtin_usable_when_unshadowed() {
    assert_eq!(evals("find(\"hello\", \"ll\")").unwrap(), "2");
}

#[test]
fn question_persist_roundtrip() {
    let src = "def f(l):\n    at(l, 0)?\n";
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    let txt = persist::to_string(&g);
    let mut g2 = persist::load(&mut std::io::Cursor::new(txt)).unwrap();
    assert_eq!(g.len(), g2.len());
    let m2 = parse_source("print(f([4]))\n").unwrap();
    let root = lower_module(&mut g2, &m2);
    run_module(&g2, root).unwrap();
}
