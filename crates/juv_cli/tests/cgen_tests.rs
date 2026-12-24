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
fn crystal_banner_n(err: &str, n: usize) -> bool {
    err.contains(&format!("{n} fn compilées")) || err.contains(&format!("{n} fns compiled"))
}

const FIB: &str = "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\nprint(fib(20))\n";
/// Interpreted == compiled: `juv trace` then `juv run --crystal`
/// must produce the same output as `juv run`.
#[test]
fn crystal_matches_interpreter() {
    if !have_cc() {
        return; // no C compiler → test skipped
    }
    let d = dir("a");
    std::fs::write(d.join("f.juv"), FIB).unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    assert!(c_ok && crystal_banner(&c_err));
    std::fs::remove_dir_all(&d).ok();
}

/// A fn outside the perimeter (`print`) stays interpreted while the
/// supported fn goes native — the program keeps the same result.
#[test]
fn unsupported_fn_stays_interpreted() {
    if !have_cc() {
        return;
    }
    let d = dir("b");
    std::fs::write(
        d.join("f.juv"),
        "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\ndef show(n):\n    print(\"fib =\", n)\nshow(fib(10))\n",
    )
    .unwrap();
    run(&d, &["trace", "f.juv"]);
    let (out, _, ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert!(ok);
    assert_eq!(out.trim(), "fib = 55");
    std::fs::remove_dir_all(&d).ok();
}

/// Soft deopt (C9): unknown signature → the call falls back to
/// the interpreter ([deopt] note on stderr), the program continues.
#[test]
fn crystal_deopts_to_interpreter() {
    if !have_cc() {
        return;
    }
    let d = dir("c");
    std::fs::write(d.join("f.juv"), "def f(x):\n    return x\nprint(f(5))\n").unwrap();
    run(&d, &["trace", "f.juv"]);
    std::fs::write(d.join("f.juv"), "def f(x):\n    return x\nprint(f(\"yo\"))\n").unwrap();
    let (out, err, ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert!(ok, "the deopt must not break the program: {err}");
    assert_eq!(out.trim(), "yo");
    assert!(err.contains("deopt") && err.contains("broken crystal"));
    std::fs::remove_dir_all(&d).ok();
}

/// Float natif : sig "float" → double en C ; int → ret Float (`/`)
/// and mixed int+float sig → results strictly equal to interpreted.
#[test]
fn float_and_mixed_sigs_compile() {
    if !have_cc() {
        return;
    }
    let d = dir("f");
    std::fs::write(
        d.join("f.juv"),
        "def sq(x):\n    return x * x\ndef half(n):\n    return n / 2\ndef scale(a, b):\n    return a * b + b\n\
         print(sq(2.5), half(7), scale(3, 1.5))\nfor i in range(10):\n    sq(2.5)\n    half(7)\n    scale(3, 1.5)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    assert!(c_ok && crystal_banner_n(&c_err, 3));
    std::fs::remove_dir_all(&d).ok();
}
