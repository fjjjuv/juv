//! Features 9 — suite : type(), super explicite, class en scope fn.

use juv_eval::Session;

fn evals(src: &str) -> Result<Option<String>, String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src)
}

fn eval_str(src: &str) -> String {
    std::env::set_var("JUV_LANG", "en");
    evals(src).unwrap().unwrap_or_else(|| "none".into())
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
    // `A.m(self, args)` — explicit parent-method call.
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
