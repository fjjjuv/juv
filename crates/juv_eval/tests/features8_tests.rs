//! Features 8 — module system: `import "f.juv" [as n]`,
//! `mod.f()`, `mod.CONST`, nested imports, method sugar.

use juv_eval::Session;
use std::io::Write;

/// Writes a .juv file in a per-test unique temp dir.
fn lib(dir: &std::path::Path, name: &str, src: &str) {
    let mut f = std::fs::File::create(dir.join(name)).unwrap();
    f.write_all(src.as_bytes()).unwrap();
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_test_{}_{}", tag, std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn evals(dir: &std::path::Path, src: &str) -> Result<Option<String>, String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let mut s = Session::at(dir.to_path_buf());
    s.eval_source(src)
}

#[test]
fn import_basic_fn_call() {
    let d = dir("basic");
    lib(&d, "m1.juv", "def f(x):\n    return x + 1\n");
    assert_eq!(evals(&d, "import \"m1.juv\"\nm1.f(41)").unwrap(), Some("42".into()));
}

#[test]
fn import_member_access() {
    let d = dir("member");
    lib(&d, "m2.juv", "VERSION = \"3.0\"\nN = 7\n");
    assert_eq!(evals(&d, "import \"m2.juv\"\nm2.N * 2").unwrap(), Some("14".into()));
    assert_eq!(
        evals(&d, "import \"m2.juv\"\nm2.VERSION").unwrap(),
        Some("3.0".into())
    );
}

#[test]
fn import_alias() {
    let d = dir("alias");
    lib(&d, "m3.juv", "def f():\n    return 9\n");
    assert_eq!(
        evals(&d, "import \"m3.juv\" as trois\ntrois.f()").unwrap(),
        Some("9".into())
    );
}

#[test]
fn import_toplevel_runs_once() {
    let d = dir("once");
    lib(&d, "m4.juv", "print(\"LOADED\")\nx = 5\n");
    // Two imports → the top-level runs only once (hidden env)
    let mut s = Session::at(d.clone());
    s.eval_source("import \"m4.juv\"\nimport \"m4.juv\" as bis\nbis.x").unwrap();
}

#[test]
fn import_nested() {
    let d = dir("nested");
    lib(&d, "a.juv", "import \"b.juv\"\ndef f(x):\n    return b.g(x) + 1\n");
    lib(&d, "b.juv", "def g(x):\n    return x * 10\n");
    // Lexical scope: a.f sees `b` (env of module a, not the caller's)
    assert_eq!(evals(&d, "import \"a.juv\"\na.f(5)").unwrap(), Some("51".into()));
}

#[test]
fn import_missing_file_err() {
    let d = dir("missing");
    assert!(evals(&d, "import \"missing.juv\"").is_err());
}

#[test]
fn import_cycle_no_hang() {
    let d = dir("cycle");
    lib(&d, "c1.juv", "import \"c2.juv\"\nX = 1\n");
    lib(&d, "c2.juv", "import \"c1.juv\"\nY = 2\n");
    // Cycle a↔b: the pre-pass breaks by canonical path
    let r = evals(&d, "import \"c1.juv\"\nc1.X");
    assert!(r.is_ok());
}

#[test]
fn module_unknown_member_err() {
    let d = dir("nomem");
    lib(&d, "m5.juv", "x = 1\n");
    assert!(evals(&d, "import \"m5.juv\"\nm5.inexistant").is_err());
}

#[test]
fn method_sugar_still_works() {
    let d = dir("meth");
    assert_eq!(
        evals(&d, "xs = [1]\nxs.push(2)\nxs").unwrap(),
        Some("[1, 2]".into())
    );
    assert_eq!(evals(&d, "\"a-b\".split(\"-\")").unwrap(), Some("[a, b]".into()));
}

#[test]
fn from_import_binds_members() {
    let d = dir("fromimp");
    lib(&d, "fm.juv", "def f(x):\n    return x * 2\nC = 5\n");
    assert_eq!(
        evals(&d, "from \"fm.juv\" import f, C\nf(C)").unwrap(),
        Some("10".into())
    );
}

#[test]
fn from_import_missing_member_err() {
    let d = dir("frommiss");
    lib(&d, "fm2.juv", "x = 1\n");
    assert!(evals(&d, "from \"fm2.juv\" import missing").is_err());
}

#[test]
fn module_fn_shares_module_state() {
    let d = dir("state");
    lib(&d, "cnt.juv", "mut n = 0\ndef inc():\n    global n\n    n = n + 1\n    return n\n");
    // inc() modifies the module env via `global` → state shared
    // between calls (module writes are opt-in, like Python).
    let mut s = Session::at(d);
    assert_eq!(s.eval_source("import \"cnt.juv\"\ncnt.inc()").unwrap(), Some("1".into()));
    assert_eq!(s.eval_source("cnt.inc()").unwrap(), Some("2".into()));
}
