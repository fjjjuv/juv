//! Builtins I/O (fichiers, env, args) + affichage objet par défaut.
use juv_eval::Session;

fn evals(src: &str) -> Option<String> {
    Session::new().eval_source(src).ok()?
}
fn evals_in(s: &mut Session, src: &str) -> Option<String> {
    s.eval_source(src).unwrap()
}

#[test]
fn file_roundtrip() {
    let d = std::env::temp_dir().join("juv_io_test");
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("f.txt");
    let mut s = Session::at(d.clone());
    evals_in(&mut s, "write_file(\"f.txt\", \"a\\nb\\n\")");
    assert_eq!(
        evals_in(&mut s, "read_file(\"f.txt\")").unwrap(),
        "a\nb\n"
    );
    assert_eq!(
        evals_in(&mut s, "len(read_lines(\"f.txt\"))").unwrap(),
        "2"
    );
    evals_in(&mut s, "append_file(\"f.txt\", \"c\\n\")");
    assert_eq!(
        evals_in(&mut s, "len(read_lines(\"f.txt\"))").unwrap(),
        "3"
    );
    let _ = p;
}

#[test]
fn exists_and_env() {
    let d = std::env::temp_dir().join("juv_io_test2");
    std::fs::create_dir_all(&d).unwrap();
    let mut s = Session::at(d);
    evals_in(&mut s, "write_file(\"x.txt\", \"hi\")");
    assert_eq!(evals_in(&mut s, "exists(\"x.txt\")").unwrap(), "true");
    assert_eq!(evals_in(&mut s, "exists(\"zz.txt\")").unwrap(), "false");
    assert_eq!(
        evals_in(&mut s, "env_var(\"PATH\") != none").unwrap(),
        "true"
    );
    assert!(evals_in(&mut s, "env_var(\"JUV_NOPE_XYZ\")").is_none());
}

#[test]
fn read_missing_errors() {
    assert!(Session::new()
        .eval_source("read_file(\"no_such_f_xyz.txt\")")
        .is_err());
}

#[test]
fn write_bad_type_errors() {
    assert!(Session::new()
        .eval_source("write_file(\"f\", 42)")
        .is_err());
}

#[test]
fn object_default_display() {
    let mut s = Session::new();
    evals_in(&mut s, "class P:\n    def init(self, x):\n        self.x = x\n");
    // Pas de dunder str → `<P>` (avant : stack overflow)
    assert_eq!(evals_in(&mut s, "str(P(3))").unwrap(), "<P>");
    assert_eq!(evals_in(&mut s, "f\"{P(9)}\"").unwrap(), "<P>");
}

#[test]
fn object_dunder_still_wins() {
    let mut s = Session::new();
    evals_in(
        &mut s,
        "class P:\n    def str(self):\n        \"custom\"\n",
    );
    assert_eq!(evals_in(&mut s, "str(P())").unwrap(), "custom");
}

#[test]
fn method_calling_builtin_works() {
    // Les builtins restent visibles depuis les corps de méthodes
    let mut s = Session::new();
    evals_in(
        &mut s,
        "class C:\n    def size(self):\n        len([1, 2, 3])\n",
    );
    assert_eq!(evals_in(&mut s, "C().size()").unwrap(), "3");
}
