//! Kwargs `f(x=1)`, `*l` in call, `def f(*rest)` — named args.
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
fn kwargs_basic() {
    let mut s = Session::new();
    evals_in(&mut s, "def f(a, b=10): return a + b");
    assert_eq!(evals_in(&mut s, "f(1)").unwrap(), "11");
    assert_eq!(evals_in(&mut s, "f(a=5)").unwrap(), "15");
    assert_eq!(evals_in(&mut s, "f(1, b=2)").unwrap(), "3");
    assert_eq!(evals_in(&mut s, "f(b=4, a=3)").unwrap(), "7");
}

#[test]
fn kwargs_errors() {
    assert!(run("def f(a): return a\nf(z=1)").is_err()); // unknown
    assert!(run("def f(a): return a\nf(1, a=2)").is_err()); // duplicate
    assert!(run("len(x=1)").is_err()); // kwargs sur builtin
    assert!(run("f = lambda x: x\nf(x=1)").is_err()); // lambda
}

#[test]
fn star_args_call() {
    let mut s = Session::new();
    evals_in(&mut s, "def add(a, b, c): return a + b + c");
    evals_in(&mut s, "l = [1, 2, 3]");
    assert_eq!(evals_in(&mut s, "add(*l)").unwrap(), "6");
    assert_eq!(evals_in(&mut s, "add(*[1, 2], 3)").unwrap(), "6");
    assert_eq!(evals_in(&mut s, "add(1, *[2, 3])").unwrap(), "6");
}

#[test]
fn star_args_errors() {
    assert!(run("def f(a): return a\nf(*[1, 2])").is_err());
    assert!(run("def f(a): return a\nf(*5)").is_err());
}

#[test]
fn star_param_def() {
    let mut s = Session::new();
    evals_in(&mut s, "def f(a, *rest): return a + sum(rest)");
    assert_eq!(evals_in(&mut s, "f(1)").unwrap(), "1");
    assert_eq!(evals_in(&mut s, "f(1, 2, 3, 4)").unwrap(), "10");
    // *rest seul : tout va dedans
    evals_in(&mut s, "def g(*xs): return len(xs)");
    assert_eq!(evals_in(&mut s, "g(1, 2, 3)").unwrap(), "3");
    assert_eq!(evals_in(&mut s, "g()").unwrap(), "0");
}

#[test]
fn star_and_kwargs_mixed() {
    let mut s = Session::new();
    evals_in(&mut s, "def f(a, b=1, *r): return [a, b, r]");
    assert_eq!(evals_in(&mut s, "f(0)").unwrap(), "[0, 1, []]");
    assert_eq!(evals_in(&mut s, "f(0, 5, 6, 7)").unwrap(), "[0, 5, [6, 7]]");
    assert_eq!(evals_in(&mut s, "f(0, b=9, *[])").unwrap(), "[0, 9, []]");
}

#[test]
fn kwargs_init_class() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "class P:\n  def init(self, x=0, y=0):\n    self.x = x\n    self.y = y",
    );
    evals_in(&mut s, "p = P(y=9, x=1)");
    assert_eq!(evals_in(&mut s, "p.x * 100 + p.y").unwrap(), "109");
}

#[test]
fn kwargs_method() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "class C:\n  def m(self, a=1, b=2): return a * 10 + b",
    );
    evals_in(&mut s, "c = C()");
    assert_eq!(evals_in(&mut s, "c.m()").unwrap(), "12");
    assert_eq!(evals_in(&mut s, "c.m(b=7)").unwrap(), "17");
    assert_eq!(evals_in(&mut s, "c.m(5, b=3)").unwrap(), "53");
}

#[test]
fn star_param_must_be_last() {
    assert!(run("def f(*a, b): return a").is_err());
}
