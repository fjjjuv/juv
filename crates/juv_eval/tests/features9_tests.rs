//! Features 9 — POO : `class`, `init`, `self`, méthodes, `obj.x`,
//! `obj.x = v`, attributs de classe partagés, plusieurs instances.

use juv_eval::Session;

fn evals(src: &str) -> Result<Option<String>, String> {
    Session::new().eval_source(src)
}

fn eval_str(src: &str) -> String {
    evals(src).unwrap().unwrap_or_else(|| "none".into())
}

#[test]
fn class_init_and_method() {
    assert_eq!(
        eval_str(
            "class P:\n    def init(self, x):\n        self.x = x\n    def get(self):\n        return self.x\np = P(7)\np.get()"
        ),
        "7"
    );
}

#[test]
fn object_field_read_write() {
    assert_eq!(
        eval_str("class P:\n    pass\np = P()\np.x = 5\np.x"),
        "5"
    );
}

#[test]
fn class_no_init_ok() {
    assert_eq!(
        eval_str("class P:\n    pass\np = P()\np"),
        "<object>"
    );
}

#[test]
fn method_returns_self_chains() {
    assert_eq!(
        eval_str(
            "class B:\n    def init(self):\n        self.n = 0\n    def add(self):\n        self.n = self.n + 1\n        return self\nb = B()\nb.add().add().add()\nb.n"
        ),
        "3"
    );
}

#[test]
fn class_attr_shared() {
    assert_eq!(
        eval_str(
            "class C:\n    total = 0\n    def bump(self):\n        C.total = C.total + 1\n        return C.total\na = C()\nb = C()\na.bump()\nb.bump()\nC.total"
        ),
        "2"
    );
}

#[test]
fn two_classes_same_method_name() {
    // Régression : `init` résolu PAR NŒUD, pas par nom global —
    // deux classes avec `init` ne se mélangent pas.
    assert_eq!(
        eval_str(
            "class A:\n    def init(self, x):\n        self.v = x\nclass B:\n    def init(self):\n        self.v = 99\na = A(5)\nb = B()\na.v + b.v"
        ),
        "104"
    );
}

#[test]
fn init_args_error_without_init() {
    assert!(evals("class P:\n    pass\nP(1)").is_err());
}

#[test]
fn unknown_method_err() {
    assert!(evals("class P:\n    pass\nP().boom()").is_err());
}

#[test]
fn method_sees_module_globals() {
    // Portée lexicale : le corps de méthode voit les globales du scope
    // de définition (FACTOR lu dans `mul`).
    assert_eq!(
        eval_str(
            "FACTOR = 3\nclass M:\n    def mul(self, x):\n        return x * FACTOR\nM().mul(4)"
        ),
        "12"
    );
}

#[test]
fn objects_are_distinct() {
    assert_eq!(
        eval_str(
            "class P:\n    pass\na = P()\nb = P()\na.x = 1\nb.x = 2\na.x * 10 + b.x"
        ),
        "12"
    );
}

#[test]
fn inheritance_override_and_chain() {
    assert_eq!(
        eval_str(
            "class A:\n    def who(self):\n        return \"A\"\n    def base_v(self):\n        return 1\nclass B(A):\n    def who(self):\n        return \"B\"\nB().who()"
        ),
        "B"
    );
    assert_eq!(eval_str("class A:\n    def v(self):\n        return 4\nclass B(A):\n    pass\nclass C(B):\n    pass\nC().v()"), "4");
}

#[test]
fn inherited_init() {
    assert_eq!(
        eval_str(
            "class A:\n    def init(self, x):\n        self.x = x\nclass B(A):\n    pass\nB(9).x"
        ),
        "9"
    );
}

#[test]
fn isinstance_walks_chain() {
    assert_eq!(
        eval_str(
            "class A:\n    pass\nclass B(A):\n    pass\nisinstance(B(), A)"
        ),
        "true"
    );
    assert_eq!(
        eval_str("class A:\n    pass\nclass B:\n    pass\nisinstance(B(), A)"),
        "false"
    );
}

#[test]
fn type_returns_class() {
    assert_eq!(
        eval_str("class A:\n    pass\na = A()\ntype(a) == A"),
        "true"
    );
    assert_eq!(eval_str("type(5)"), "int");
}

#[test]
fn base_must_be_class() {
    assert!(evals("class B(5):\n    pass").is_err());
}

#[test]
fn unbound_method_super_idiom() {
    // `A.m(self, args)` — appel de méthode parente explicite.
    assert_eq!(
        eval_str(
            "class A:\n    def v(self):\n        return 3\nclass B(A):\n    def v(self):\n        return A.v(self) * 4\nB().v()"
        ),
        "12"
    );
}

#[test]
fn class_in_function_scope() {
    assert_eq!(
        eval_str(
            "def make():\n    class P:\n        def init(self):\n            self.v = 8\n    return P()\nmake().v"
        ),
        "8"
    );
}
