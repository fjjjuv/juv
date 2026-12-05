//! Exceptions typées : `raise Obj()`, `except Classe [as e]:`,
//! clauses multiples, compat `except e:` (binding catch-all).

use juv_eval::Session;

fn evals(src: &str) -> String {
    Session::new()
        .eval_source(src)
        .unwrap()
        .unwrap_or_else(|| panic!("{src:?} : pas de valeur"))
}

fn run(src: &str) -> Result<Option<String>, String> {
    Session::new()
        .eval_source(src)
        .map_err(|e| e.to_string())
}

fn runs_ok(src: &str) -> bool {
    run(src).is_ok()
}

const CLASSES: &str = "class MonErr:\n  def init(self, m): self.m = m\nclass SousErr(MonErr): pass\nclass Autre: pass\n";

#[test]
fn except_typed_catches() {
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    assert_eq!(
        s.eval_source("try:\n  raise MonErr(\"x\")\nexcept MonErr as e:\n  e.m")
            .unwrap()
            .unwrap(),
        "x"
    );
}

#[test]
fn except_typed_inherited() {
    // SousErr hérite de MonErr → attrapée par la clause parente
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    assert_eq!(
        s.eval_source(
            "try:\n  raise SousErr(\"y\")\nexcept MonErr as e:\n  e.m"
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
        .eval_source("try:\n  raise MonErr(\"z\")\nexcept Autre:\n  1")
        .unwrap_err();
    assert!(e.to_string().contains("MonErr"), "{e}");
}

#[test]
fn except_multi_clauses_order() {
    let mut s = Session::new();
    s.eval_source(CLASSES).unwrap();
    // SousErr matche la clause spécifique avant le parent
    assert_eq!(
        s.eval_source(
            "try:\n  raise SousErr(0)\nexcept SousErr:\n  \"sous\"\nexcept MonErr:\n  \"parent\""
        )
        .unwrap()
        .unwrap(),
        "sous"
    );
    // ordre inversé : le parent gagne (premier match)
    assert_eq!(
        s.eval_source(
            "try:\n  raise SousErr(0)\nexcept MonErr:\n  \"parent\"\nexcept SousErr:\n  \"sous\""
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
    // payload objet → e reçoit l'objet, pas le message
    assert!(runs_ok(
        "class E:\n  def init(self, m): self.m = m\ntry:\n  raise E(\"m1\")\nexcept e:\n  assert e.m == \"m1\""
    ));
}

#[test]
fn except_string_raise_never_typed() {
    // `raise "s"` n'est pas un objet → clause typée ne matche pas
    let e = run(
        "class E: pass\ntry:\n  raise \"s\"\nexcept E:\n  1"
    );
    assert!(e.is_err());
}

#[test]
fn except_internal_error_binds_message() {
    // erreur interne (pas de payload) → binding = message
    assert_eq!(
        evals("try:\n  x = 1 / 0\nexcept e:\n  e"),
        "division par zéro"
    );
}

#[test]
fn except_finally_still_runs() {
    // finally s'exécute, puis l'erreur remonte (except externe la
    // capture) — l'effet de bord du finally est visible.
    assert_eq!(
        evals("log = []\ntry:\n  try:\n    raise \"x\"\n  finally:\n    push(log, 1)\nexcept e:\n  pass\nlog"),
        "[1]"
    );
}

#[test]
fn raise_object_display() {
    // message d'erreur pour un objet : nom de classe lisible
    let e = run("class Zig: pass\nraise Zig()").unwrap_err();
    assert!(e.contains("Zig"), "{e}");
}
