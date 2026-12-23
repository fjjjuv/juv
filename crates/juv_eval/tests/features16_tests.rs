//! `@d` decorators on def/class + nested `def` closures.
use juv_eval::Session;

fn evals_in(s: &mut Session, src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    s.eval_source(src).unwrap()
}
fn run(src: &str) -> Result<Option<String>, String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new()
        .eval_source(src)
        .map_err(|e| e.to_string())
}

#[test]
fn decorator_basic() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def twice(f):\n  def w(*a): return f(*a) * 2\n  return w",
    );
    evals_in(&mut s, "@twice\ndef f(x): return x + 1");
    assert_eq!(evals_in(&mut s, "f(4)").unwrap(), "10");
}

#[test]
fn decorator_stacked_order() {
    // @d1 @d2 def f → f = d1(d2(f)) — le plus proche d'abord
    let mut s = Session::new();
    evals_in(&mut s, "def d1(f):\n  def w(*a): return \"1\" + str(f(*a))\n  return w");
    evals_in(&mut s, "def d2(f):\n  def w(*a): return \"2\" + str(f(*a))\n  return w");
    evals_in(&mut s, "@d1\n@d2\ndef f(x): return x");
    assert_eq!(evals_in(&mut s, "f(\"X\")").unwrap(), "12X");
}

#[test]
fn decorator_factory() {
    // `@mk("A")` — parameterized decorator (decorator factory)
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def mk(t):\n  def deco(f):\n    def w(*a): return t + str(f(*a))\n    return w\n  return deco",
    );
    evals_in(&mut s, "@mk(\"T\")\ndef f(x): return x * 2");
    assert_eq!(evals_in(&mut s, "f(5)").unwrap(), "T10");
}

#[test]
fn decorator_on_class() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def tag(c):\n  def w(*a):\n    o = c(*a)\n    o.tagged = 1\n    return o\n  return w",
    );
    evals_in(&mut s, "@tag\nclass P:\n  def init(self, x): self.x = x");
    evals_in(&mut s, "p = P(3)");
    assert_eq!(evals_in(&mut s, "p.tagged").unwrap(), "1");
    assert_eq!(evals_in(&mut s, "p.x").unwrap(), "3");
}

#[test]
fn nested_def_captures() {
    // Each `outer` call produces a DISTINCT closure:
    // `inner` captures the `x` of ITS execution.
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def outer(x):\n  def inner(): return x + 1\n  return inner",
    );
    evals_in(&mut s, "a = outer(1)");
    evals_in(&mut s, "b = outer(100)");
    assert_eq!(evals_in(&mut s, "a()").unwrap(), "2");
    assert_eq!(evals_in(&mut s, "b()").unwrap(), "101");
}

#[test]
fn nested_def_param_shadows_global() {
    // A decorator param `f` eclipses the top-level `def f`
    let mut s = Session::new();
    evals_in(&mut s, "def d(f):\n  def w(*a): return f(*a)\n  return w");
    evals_in(&mut s, "g = d(lambda x: \"G\")");
    evals_in(&mut s, "def f(x): return x");
    assert_eq!(evals_in(&mut s, "g(\"!\")").unwrap(), "G");
}

#[test]
fn decorator_errors() {
    assert!(run("@\ndef f(): pass").is_err()); // no expression
    assert!(run("@1\ndef f(): pass").is_err()); // non appelable
    assert!(run("x = 1\n@x").is_err()); // no def/class
    assert!(run("def f(): pass\n@f\nx = 2").is_err()); // pas un def
}
