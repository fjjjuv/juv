//! Dunder protocols wired to builtins/operators (N31):
//! `len(o)`→`o.len()`, `x in o`→`o.contains(x)`, `o[k]`→`getitem`,
//! `o[k]=v`→`setitem`, `del o[k]`→`delitem`, `for x in o`→`iter`,
//! `a op b`→`add`/…+`radd`/…, `==`→`eq` (`!=`→`ne` ou `not eq`),
//! `-o`→`neg`, `o()`→`call`, `int/float/abs/list/set(o)`→dunders.
//! Method home = enclosing scope: `def len` may call builtin `len`.

use juv_eval::{run_module, Session};
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

fn evals(src: &str) -> Option<String> {
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src).ok()?
}

fn run(src: &str) -> Result<(), juv_eval::EvalError> {
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root)
}

#[test]
fn len_contains_getitem() {
    let src = "class V:\n    def init(self, xs):\n        self.xs = xs\n    def len(self):\n        return len(self.xs)\n    def contains(self, x):\n        return x in self.xs\n    def getitem(self, i):\n        return self.xs[i]\nv = V([1, 2, 3])\nprint(len(v))\nprint(2 in v)\nprint(9 in v)\nprint(v[1])\n";
    let mut s = Session::new();
    std::env::set_var("JUV_LANG", "en");
    s.eval_source(src).unwrap();
}

#[test]
fn setitem_delitem() {
    let mut s = Session::new();
    std::env::set_var("JUV_LANG", "en");
    s.eval_source("class V:\n    def init(self):\n        self.xs = [1, 2]\n    def setitem(self, i, v):\n        self.xs[i] = v\n    def delitem(self, i):\n        del self.xs[i]\nv = V()\nv[0] = 9\ndel v[1]\n").unwrap();
    assert_eq!(s.eval_source("v.xs").unwrap(), Some("[9]".to_string()));
}

#[test]
fn arith_and_reflected() {
    let mut s = Session::new();
    std::env::set_var("JUV_LANG", "en");
    s.eval_source("class V:\n    def init(self, xs):\n        self.xs = xs\n    def add(self, o):\n        return V(self.xs + o.xs)\n    def radd(self, o):\n        return V(o + self.xs)\n    def eq(self, o):\n        return self.xs == o.xs\n").unwrap();
    assert_eq!(s.eval_source("(V([1]) + V([2])).xs").unwrap(), Some("[1, 2]".to_string()));
    assert_eq!(s.eval_source("([9] + V([1])).xs").unwrap(), Some("[9, 1]".to_string()));
    assert_eq!(s.eval_source("V([1]) == V([1])").unwrap(), Some("true".to_string()));
    // `!=` sans `ne` → `not eq`
    assert_eq!(s.eval_source("V([1]) != V([2])").unwrap(), Some("true".to_string()));
    assert_eq!(s.eval_source("V([1]) != V([1])").unwrap(), Some("false".to_string()));
}

#[test]
fn iter_call_neg_conv() {
    let mut s = Session::new();
    std::env::set_var("JUV_LANG", "en");
    s.eval_source("class V:\n    def init(self, xs):\n        self.xs = xs\n    def iter(self):\n        return self.xs\n    def call(self, x):\n        return x * 2\n    def neg(self):\n        return 0 - 1\n    def int(self):\n        return 42\n").unwrap();
    let v = "v = V([1, 2])\n";
    s.eval_source(v).unwrap();
    assert_eq!(s.eval_source("list(v)").unwrap(), Some("[1, 2]".to_string()));
    assert_eq!(s.eval_source("v(21)").unwrap(), Some("42".to_string()));
    assert_eq!(s.eval_source("-v").unwrap(), Some("-1".to_string()));
    assert_eq!(s.eval_source("int(v)").unwrap(), Some("42".to_string()));
    assert_eq!(s.eval_source("set(v)").unwrap(), Some("{1, 2}".to_string()));
}

#[test]
fn method_named_len_calls_builtin() {
    // `def len` inside a class must NOT shadow builtin `len`.
    assert_eq!(
        evals("class V:\n    def init(self):\n        self.xs = [1, 2]\n    def len(self):\n        return len(self.xs)\nprint(V().len())\n"),
        None
    );
    let mut s = Session::new();
    std::env::set_var("JUV_LANG", "en");
    s.eval_source("class V:\n    def init(self):\n        self.xs = [1, 2]\n    def len(self):\n        return len(self.xs)\n").unwrap();
    assert_eq!(s.eval_source("V().len()").unwrap(), Some("2".to_string()));
    assert_eq!(s.eval_source("len(V())").unwrap(), Some("2".to_string()));
}

#[test]
fn no_dunder_falls_back() {
    // Object sans `len` → erreur builtin normale, pas de silence.
    assert!(run("class A:\n    pass\nprint(len(A()))\n").is_err());
    // Object sans `call` → non appelable.
    assert!(run("class A:\n    pass\nA()()\n").is_err());
}

#[test]
fn dunder_in_vm_fn() {
    // Same dispatch through the compiled VM path (Bin/SBin2St/Iter).
    let mut s = Session::new();
    std::env::set_var("JUV_LANG", "en");
    s.eval_source("class P:\n    def init(self, a):\n        self.a = a\n    def len(self):\n        return len(self.a)\n    def add(self, o):\n        return P(self.a + o.a)\n    def getitem(self, i):\n        return self.a[i]\n    def iter(self):\n        return self.a\n    def contains(self, x):\n        return x in self.a\n").unwrap();
    s.eval_source("def f(p, q):\n    s = 0\n    for x in p:\n        s = s + x\n    t = p + q\n    return [len(p), p[0], 3 in p, s]\n").unwrap();
    assert_eq!(s.eval_source("f(P([1, 2]), P([3]))").unwrap(), Some("[2, 1, false, 3]".to_string()));
}
