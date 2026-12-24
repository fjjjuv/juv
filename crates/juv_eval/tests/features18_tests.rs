//! Typed exceptions: `raise Obj()`, `except Classe [as e]:`,
//! clauses multiples, compat `except e:` (binding catch-all).

use juv_eval::Session;

fn evals(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new()
        .eval_source(src)
        .unwrap()
        .unwrap_or_else(|| panic!("{src:?} : pas de valeur"))
}

fn run(src: &str) -> Result<Option<String>, String> {
    std::env::set_var("JUV_LANG", "en");
    Session::new()
        .eval_source(src)
        .map_err(|e| e.to_string())
}

fn runs_ok(src: &str) -> bool {
    run(src).is_ok()
}

const CLASSES: &str = "class MyErr:\n  def init(self, m): self.m = m\nclass SubErr(MyErr): pass\nclass Other: pass\n";

#[test]
fn except_typed_catches() {
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    assert_eq!(
        s.eval_source("try:\n  raise MyErr(\"x\")\nexcept MyErr as e:\n  e.m")
            .unwrap()
            .unwrap(),
        "x"
    );
}

#[test]
fn except_typed_inherited() {
    // SubErr inherits MyErr → caught by the parent clause
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    assert_eq!(
        s.eval_source(
            "try:\n  raise SubErr(\"y\")\nexcept MyErr as e:\n  e.m"
        )
        .unwrap()
        .unwrap(),
        "y"
    );
}

#[test]
fn except_no_match_propagates() {
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    let e = s
        .eval_source("try:\n  raise MyErr(\"z\")\nexcept Other:\n  1")
        .unwrap_err();
    assert!(e.to_string().contains("MyErr"), "{e}");
}

#[test]
fn except_multi_clauses_order() {
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    // SubErr matches the specific clause before the parent
    assert_eq!(
        s.eval_source(
            "try:\n  raise SubErr(0)\nexcept SubErr:\n  \"sub\"\nexcept MyErr:\n  \"parent\""
        )
        .unwrap()
        .unwrap(),
        "sub"
    );
    // reversed order: the parent wins (first match)
    assert_eq!(
        s.eval_source(
            "try:\n  raise SubErr(0)\nexcept MyErr:\n  \"parent\"\nexcept SubErr:\n  \"sub\""
        )
        .unwrap()
        .unwrap(),
        "parent"
    );
}

#[test]
fn except_bare_catchall() {
    assert_eq!(
        evals("class E: pass\ntry:\n  raise E()\nexcept:\n  \"vu\""),
        "vu"
    );
}

#[test]
fn except_binding_compat() {
    // `except e:` (e pas une classe) lie le message — compat M1
    assert_eq!(
        evals("try:\n  raise \"boom\"\nexcept e:\n  e"),
        "boom"
    );
    // object payload → e receives the object, not the message
    assert!(runs_ok(
        "class E:\n  def init(self, m): self.m = m\ntry:\n  raise E(\"m1\")\nexcept e:\n  assert e.m == \"m1\""
    ));
}

#[test]
fn except_string_raise_never_typed() {
    // `raise "s"` is not an object → typed clause does not match
    let e = run(
        "class E: pass\ntry:\n  raise \"s\"\nexcept E:\n  1"
    );
    assert!(e.is_err());
}

#[test]
fn except_internal_error_binds_message() {
    // internal error (no payload) → binding = message
    assert_eq!(
        evals("try:\n  x = 1 / 0\nexcept e:\n  e"),
        "division by zero"
    );
}

#[test]
fn except_finally_still_runs() {
    // finally runs, then the error propagates (outer except
    // capture) — l'effet de bord du finally est visible.
    assert_eq!(
        evals("log = []\ntry:\n  try:\n    raise \"x\"\n  finally:\n    push(log, 1)\nexcept e:\n  pass\nlog"),
        "[1]"
    );
}

#[test]
fn raise_object_display() {
    // error message for an object: readable class name
    let e = run("class Zig: pass\nraise Zig()").unwrap_err();
    assert!(e.contains("Zig"), "{e}");
}
