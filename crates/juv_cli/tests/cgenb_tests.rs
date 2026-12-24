//! E2E C codegen (E2): interpreted result == native result.
//! Skipped if no C compiler is available.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn have_cc() -> bool {
    ["cc", "gcc", "clang"].iter().any(|cc| {
        Command::new(cc)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn run(dir: &std::path::Path, args: &[&str]) -> (String, String, bool) {
    let o = Command::new(juv())
        .args(args)
        .current_dir(dir)
        .env("JUV_CG_DEBUG", "1")
        .env("JUV_LANG", "en")
        .env("JUV_CRYSTAL_AUTO", "0")
        .output()
        .unwrap();
    eprintln!("── juv {args:?}\n[out] {}\n[err] {}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr));
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_cgen_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Crystal banners in both languages (EN default, FR possible
/// via JUV_LANG / ~/.juv/config inherited from the test process).
fn crystal_banner(err: &str) -> bool {
    err.contains("fn compilées") || err.contains("fns compiled")
}

const FIB: &str = "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\nprint(fib(20))\n";
/// Native lists (v0 read-only): `list<int>` → `[len|data]` buffer,
/// `xs[i]`/`len`/`for x in xs` — result identical to interpreted.
/// NB: `smax` must work its list at each call → big list
/// to stress the Rust→C conversion (10k elements).
#[test]
fn list_int_compiles_native() {
    if !have_cc() {
        return;
    }
    let d = dir("h");
    std::fs::write(
        d.join("f.juv"),
        "def smax(xs):\n    mut m = xs[0]\n    for x in xs:\n        if x > m:\n            m = x\n    return m\ndef total(xs):\n    mut t = 0\n    for x in xs:\n        t += x\n    return t\ndef pick(xs, i):\n    return xs[i] + len(xs)\n\
         xs = []\nfor i in range(10000):\n    xs.push(i)\nprint(smax(xs), total(xs), pick([5, 7], 0))\n\
         for i in range(9):\n    smax(xs)\n    total(xs)\n    pick([5, 7], 0)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    std::fs::remove_dir_all(&d).ok();
}

/// C8: `.gspdb` present → `juv run` crystallizes without `--crystal`;
/// `--no-crystal` disables it.
#[test]
fn auto_crystal_on_gspdb() {
    if !have_cc() {
        return;
    }
    let d = dir("g");
    std::fs::write(d.join("f.juv"), FIB).unwrap();
    run(&d, &["trace", "f.juv"]);
    let (out, err, ok) = run(&d, &["run", "f.juv"]);
    assert!(ok && crystal_banner(&err), "auto-cristal: {err}");
    assert_eq!(out.trim(), "6765");
    let (_, err, _) = run(&d, &["run", "--no-crystal", "f.juv"]);
    assert!(!crystal_banner(&err), "--no-crystal: {err}");
    std::fs::remove_dir_all(&d).ok();
}

/// Native mutation: `xs[i]=v` (+negative), `xs.push(v)` with capacity
/// retry, write-back into the Juv list after the call.
#[test]
fn list_mutation_native() {
    if !have_cc() {
        return;
    }
    let d = dir("m");
    std::fs::write(
        d.join("f.juv"),
        "def double_up(xs):\n    mut i = 0\n    while i < len(xs):\n        xs[i] = xs[i] * 2\n        i = i + 1\n    return 0\n\
         def fill(xs, n):\n    for i in range(0, n):\n        xs.push(i * i)\n    return 0\n\
         def neg(xs):\n    xs[-1] = 99\n    return xs[-1]\n\
         xs = [1, 2, 3]\nprint(double_up(xs), xs)\nys = []\nprint(fill(ys, 300), len(ys), ys[299])\n\
         print(neg(xs), xs)\nfor i in range(9):\n    w = [1, 2, 3]\n    double_up(w)\n    fill(w, 2)\n    neg(w)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    assert!(c_out.contains("[2, 4, 6]"), "out: {c_out}");
    assert!(c_out.contains("300 89401"), "out: {c_out}");
    assert!(c_out.contains("99 [2, 4, 99]"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}