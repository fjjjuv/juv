//! Eager generators: `yield` produces a return list.
use juv_eval::Session;

fn evals_in(s: &mut Session, src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    s.eval_source(src).unwrap()
}

#[test]
fn gen_basic() {
    let mut s = Session::new();
    evals_in(&mut s, "def n(k):\n    for i in range(k):\n        yield i\n");
    assert_eq!(evals_in(&mut s, "n(4)").unwrap(), "[0, 1, 2, 3]");
}

#[test]
fn gen_early_return() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def f():\n    yield 1\n    yield 2\n    return\n    yield 9\n",
    );
    assert_eq!(evals_in(&mut s, "f()").unwrap(), "[1, 2]");
}

#[test]
fn gen_empty() {
    let mut s = Session::new();
    evals_in(&mut s, "def f():\n    if false:\n        yield 1\n");
    assert_eq!(evals_in(&mut s, "f()").unwrap(), "[]");
}

#[test]
fn gen_nested() {
    // A generator called inside a generator drains ITS yields
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def inn():\n    yield 10\n    yield 20\n\n\
         def out():\n    xs = inn()\n    yield len(xs)\n",
    );
    assert_eq!(evals_in(&mut s, "out()").unwrap(), "[2]");
}

#[test]
fn gen_yield_in_loop_cond() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def f():\n    mut i = 0\n    while i < 3:\n        i = i + 1\n        yield i * 10\n",
    );
    assert_eq!(evals_in(&mut s, "f()").unwrap(), "[10, 20, 30]");
}

#[test]
fn gen_consumed_by_for() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def n():\n    yield 5\n    yield 7\n\nmut t = 0\nfor x in n():\n    t = t + x\n",
    );
    assert_eq!(evals_in(&mut s, "t").unwrap(), "12");
}

#[test]
fn gen_nested_def_not_gen() {
    // A yield in a NESTED fn does not make the enclosing one a gen
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def g():\n    def h():\n        yield 1\n    h()\n    42\n",
    );
    assert_eq!(evals_in(&mut s, "g()").unwrap(), "42");
}

#[test]
fn gen_in_method() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "class R:\n    def init(self, n):\n        self.n = n\n    def vals(self):\n        for i in range(self.n):\n            yield i\n",
    );
    assert_eq!(evals_in(&mut s, "R(3).vals()").unwrap(), "[0, 1, 2]");
}

#[test]
fn yield_toplevel_errors() {
    assert!(Session::new().eval_source("yield 5\n").is_err());
}

#[test]
fn gen_map_reduce() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "def n():\n    for i in range(5):\n        yield i\n",
    );
    assert_eq!(
        evals_in(&mut s, "sum(map(lambda x: x * x, n()))").unwrap(),
        "30"
    );
}
