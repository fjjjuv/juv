//! global / with / **kw / f(**d) / getattr / setattr / hasattr.

use juv_eval::Session;

fn evals(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new()
        .eval_source(src)
        .unwrap()
        .unwrap_or_else(|| panic!("{src:?} : pas de valeur"))
}

fn runs_ok(src: &str) -> bool {
    Session::new().eval_source(src).is_ok()
}

#[test]
fn global_writes_root() {
    let mut s = Session::new();
    s.eval_source("c = 0").unwrap();
    s.eval_source("def bump():\n  global c\n  c += 1").unwrap();
    s.eval_source("bump()\nbump()").unwrap();
    assert_eq!(s.eval_source("c").unwrap().unwrap(), "2");
}

#[test]
fn global_creates_at_root() {
    // `global x` without preexisting global: the var appears at module
    let mut s = Session::new();
    s.eval_source("def mk():\n  global g\n  g = 41").unwrap();
    s.eval_source("mk()").unwrap();
    assert_eq!(s.eval_source("g").unwrap().unwrap(), "41");
}

#[test]
fn local_default_unchanged() {
    // without `global`, `x = v` in a fn stays local — even when
    // the module binds `x` (module writes need `global`;
    // otherwise fns silently corrupted module vars/builtins).
    let mut s = Session::new();
    s.eval_source("x = 1\ndef f():\n  x = 99\nf()").unwrap();
    assert_eq!(s.eval_source("x").unwrap().unwrap(), "1");
    // `global` is the explicit opt-in for module writes
    s.eval_source("def h():\n  global x\n  x = 7\nh()").unwrap();
    assert_eq!(s.eval_source("x").unwrap().unwrap(), "7");
    // but a fresh name stays local
    s.eval_source("def g():\n  y = 5\ng()").unwrap();
    assert!(s.eval_source("y").is_err());
}

#[test]
fn with_enter_exit() {
    assert!(runs_ok(
        "log = []\nclass R:\n  def enter(self): push(log, \"in\")\n  def exit(self, e): push(log, \"out\")\nwith R(): pass\nassert log == [\"in\", \"out\"]"
    ));
}

#[test]
fn with_binds_enter_result() {
    assert_eq!(
        evals("class R:\n  def enter(self): return 42\n  def exit(self, e): pass\nwith R() as r:\n  r"),
        "42"
    );
}

#[test]
fn with_exit_gets_error() {
    assert!(runs_ok(
        "log = []\nclass R:\n  def exit(self, e): push(log, e)\nwith R():\n  raise \"boom\"\nassert false",
    ) == false
        && runs_ok(
            "log = []\nclass R:\n  def exit(self, e): push(log, e)\ntry:\n  with R():\n    raise \"boom\"\nexcept e: pass\nassert log == [\"boom\"]"
        )
    );
}

#[test]
fn with_exit_suppresses() {
    // truthy exit = swallows the error
    assert_eq!(
        evals("class R:\n  def exit(self, e): return true\nwith R():\n  raise \"x\"\n\"apres\""),
        "apres"
    );
}

#[test]
fn with_on_plain_value() {
    // no enter/exit → works anyway
    assert_eq!(evals("with 7 as v:\n  v + 1"), "8");
}

#[test]
fn kw_collects_extras() {
    let mut s = Session::new();
    s.eval_source("def f(a, **kw):\n  return [a, kw]").unwrap();
    assert_eq!(
        s.eval_source("f(1, x=2, y=3)").unwrap().unwrap(),
        "[1, {x: 2, y: 3}]"
    );
    assert_eq!(s.eval_source("f(1)").unwrap().unwrap(), "[1, {}]");
}

#[test]
fn kwspread_call() {
    let mut s = Session::new();
    s.eval_source("def f(a, b=0, **kw):\n  return [a, b, kw]").unwrap();
    assert_eq!(
        s.eval_source("f(1, **{\"b\": 2, \"z\": 9})").unwrap().unwrap(),
        "[1, 2, {z: 9}]"
    );
}

#[test]
fn getattr_setattr_hasattr() {
    let mut s = Session::new();
    s.eval_source("class P:\n  def init(self): self.x = 7\np = P()").unwrap();
    assert_eq!(s.eval_source("getattr(p, \"x\")").unwrap().unwrap(), "7");
    assert_eq!(s.eval_source("hasattr(p, \"y\")").unwrap().unwrap(), "false");
    assert_eq!(s.eval_source("hasattr(p, \"init\")").unwrap().unwrap(), "true");
    s.eval_source("setattr(p, \"y\", 3)").unwrap();
    assert_eq!(s.eval_source("p.y").unwrap().unwrap(), "3");
}

#[test]
fn kw_and_star_together() {
    let mut s = Session::new();
    s.eval_source("def f(a, *rest, **kw):\n  return [a, rest, kw]").unwrap();
    assert_eq!(
        s.eval_source("f(1, 2, 3, x=4)").unwrap().unwrap(),
        "[1, [2, 3], {x: 4}]"
    );
}
