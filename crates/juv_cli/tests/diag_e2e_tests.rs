//! D1 e2e — diagnostics through the real binary: stderr shows
//! `file:line:col` + excerpt + caret + hint; VM == --no-vm;
//! deep import chains name the innermost file.

use std::path::PathBuf;
use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_diag_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Runs `juv <args>` in `dir`, returns stderr text. English
/// pinned — the asserts don't depend on `juv lang` config.
fn run_err(dir: &std::path::Path, args: &[&str]) -> String {
    let o = Command::new(juv())
        .args(args)
        .current_dir(dir)
        .env("JUV_LANG", "en")
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// 500 good lines then a typo at line 501 → `:501:` in stderr.
#[test]
fn error_at_line_501_in_deep_file() {
    let d = dir("deep");
    let mut src = String::new();
    for i in 0..500 {
        src.push_str(&format!("v{i} = {i}\n"));
    }
    src.push_str("pritn(v499)\n");
    std::fs::write(d.join("deep.juv"), src).unwrap();
    let err = run_err(&d, &["run", "deep.juv"]);
    assert!(err.contains(":501:"), "missing position: {err}");
    assert!(err.contains("did you mean 'print'"), "missing hint: {err}");
    assert!(err.contains('^'), "missing caret: {err}");
}

/// a → b → c import chain: the error inside c names `c.juv`.
#[test]
fn import_chain_names_innermost_file() {
    let d = dir("chain");
    std::fs::write(d.join("c.juv"), "def go():\n    return exploded\n").unwrap();
    std::fs::write(d.join("b.juv"), "import \"c.juv\"\n").unwrap();
    std::fs::write(d.join("a.juv"), "import \"b.juv\"\nb.c.go()\n").unwrap();
    let err = run_err(&d, &["run", "a.juv"]);
    assert!(err.contains("c.juv:"), "wrong file: {err}");
    assert!(err.contains(":2:"), "wrong line: {err}");
}

/// The VM path (default) and the interpreter (--no-vm) must
/// emit the same `file:line:col` for the same failure.
#[test]
fn vm_and_interpreter_same_position() {
    let d = dir("parity");
    std::fs::write(d.join("p.juv"), "x = 1\ny = prnt(x)\n").unwrap();
    let vm = run_err(&d, &["run", "p.juv"]);
    let interp = run_err(&d, &["run", "--no-vm", "p.juv"]);
    for (name, out) in [("vm", &vm), ("interp", &interp)] {
        assert!(out.contains(":2:"), "{name} missing line: {out}");
        assert!(out.contains("did you mean"), "{name} missing hint: {out}");
    }
}

/// Boundary positions: error on line 1 AND on the last line.
#[test]
fn first_and_last_line_positions() {
    let d = dir("bounds");
    std::fs::write(d.join("first.juv"), "kaboom\n").unwrap();
    std::fs::write(d.join("last.juv"), "x = 1\ny = 2\nkaboom\n").unwrap();
    assert!(run_err(&d, &["run", "first.juv"]).contains(":1:"));
    assert!(run_err(&d, &["run", "last.juv"]).contains(":3:"));
}

/// A 600-char line with a failure at the end: the renderer
/// must not panic and must still emit a caret.
#[test]
fn very_long_line_renders_caret() {
    let d = dir("long");
    let pad = "1 + ".repeat(140);
    std::fs::write(d.join("l.juv"), &format!("x = {pad}ghost\n")).unwrap();
    let err = run_err(&d, &["run", "l.juv"]);
    assert!(err.contains("error"), "no error: {err}");
    assert!(err.contains('^'), "no caret: {err}");
}

/// JUV_LANG=fr → French message + French hint, position intact.
#[test]
fn french_error_and_hint() {
    let d = dir("fr");
    std::fs::write(d.join("f.juv"), "pritn(1)\n").unwrap();
    let o = Command::new(juv())
        .args(["run", "f.juv"])
        .current_dir(&d)
        .env("JUV_LANG", "fr")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("erreur"), "not French: {err}");
    assert!(err.contains("vouliez-vous dire 'print'"), "no fr hint: {err}");
    assert!(err.contains(":1:"), "position lost: {err}");
}
