//! `super()` + `@staticmethod` (N28/N29) :
//! - `super()` = vue « base de la classe DÉFINISSANTE » (curseur
//!   thread-local poussé à l'entrée de chaque méthode — le
//!   `__class__` cell Python). `super().m()` dispatch à la base
//!   avec `self` partagé ; multi-niveaux sans boucle.
//! - `super(C)` / `super(C, o)` / `super(o)` formes explicites.
//! - `@staticmethod` → `o.m(args)` n'injecte pas `self`.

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
    run_module(&g, root).map(|_| ())
}

const HIER: &str = "\
class A:
    def init(self):
        self.a = 1
    def hello(self):
        return \"A\"
class B(A):
    def init(self):
        super().init()
        self.b = 2
    def hello(self):
        return \"B+\" + super().hello()
class C(B):
    def init(self):
        super().init()
        self.c = 3
";

const STATIK: &str = "\
class M:
    @staticmethod
    def double(x):
        return x * 2
    def who(self):
        return \"inst\"
";

#[test]
fn super_dispatches_to_base() {
    assert_eq!(
        evals(&format!("{HIER}B().hello()")),
        Some("B+A".to_string())
    );
}

#[test]
fn super_init_multilevel_no_recursion() {
    // C→B→A : `super().init()` dans B.init doit viser A (classe de
    // définition), pas B — sinon récursion infinie.
    assert_eq!(
        evals(&format!("{HIER}c = C()\n[c.a, c.b, c.c]")),
        Some("[1, 2, 3]".to_string())
    );
}

#[test]
fn super_explicit_forms() {
    assert_eq!(
        evals(&format!(
            "{HIER}c = C()\n[super(B, c).hello(), super(c).hello()]"
        )),
        // `super(c)` = vue sur B → `B.hello` → elle-même `super()→A`.
        Some("[A, B+A]".to_string())
    );
}

#[test]
fn super_errors_are_loud() {
    assert!(run("super()").is_err()); // hors méthode
    assert!(run("def f():\n    return super()\nf()").is_err());
    assert!(run(
        "class A:\n    def m(self):\n        return 1\n\
         class B(A):\n    def m(self):\n        return super().nope()\n\
         B().m()"
    )
    .is_err());
}

#[test]
fn staticmethod_no_self_injection() {
    assert_eq!(
        evals(&format!("{STATIK}m = M()\n[M.double(5), m.double(5), m.who()]")),
        Some("[10, 10, inst]".to_string())
    );
}

#[test]
fn super_works_through_vmcalls() {
    // `g` compilé (boucle int) → `o.m()` via MCall → `super()` dans
    // la méthode doit voir le curseur poussé à l'entrée.
    assert_eq!(
        evals(
            "class A:\n    def val(self):\n        return 10\n\
             class B(A):\n    def val(self):\n        return super().val() + 5\n\
             b = B()\n\
             def g(o, n):\n    t = 0\n    i = 0\n    while i < n:\n        t = t + o.val()\n        i = i + 1\n    return t\n\
             [b.val(), g(b, 3)]"
        ),
        Some("[15, 45]".to_string())
    );
}
