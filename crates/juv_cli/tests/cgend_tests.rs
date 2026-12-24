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
fn crystal_banner_n(err: &str, n: usize) -> bool {
    err.contains(&format!("{n} fn compilées")) || err.contains(&format!("{n} fns compiled"))
}

/// `xs[i]` out of bounds in native → err=1 → clean EN error. The
/// trace is taken on a healthy version; the `.gspdb` is copied
/// to a version whose call overflows — the compiled fn runs
/// in native and the `err` buffer reports the error.
#[test]
fn list_oob_native_errors() {
    if !have_cc() {
        return;
    }
    let ok = dir("o1");
    std::fs::write(
        ok.join("f.juv"),
        "def bad(xs, i):\n    return xs[i]\nprint(bad([1], 0))\nfor i in range(9):\n    bad([1], 0)\n",
    )
    .unwrap();
    run(&ok, &["trace", "f.juv"]);
    let d = dir("o2");
    std::fs::write(
        d.join("f.juv"),
        "def bad(xs, i):\n    return xs[i]\nprint(bad([1], 99))\n",
    )
    .unwrap();
    std::fs::copy(ok.join("f.gspdb"), d.join("f.gspdb")).unwrap();
    let (_, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert!(
        !c_ok && c_err.contains("out of bounds") && c_err.contains("native"),
        "err: {c_err}"
    );
    std::fs::remove_dir_all(&ok).ok();
    std::fs::remove_dir_all(&d).ok();
}

/// Implicit return (Juv idiom `def f(n): n*n`, terminal `if`) —
/// l'`ExprStmt` de queue ≡ `return` ; `If`/`Seq` propagent la queue.
/// A fn without value (`print`) stays interpreted, equal output.
#[test]
fn implicit_return_compiles() {
    if !have_cc() {
        return;
    }
    let d = dir("imp");
    std::fs::write(
        d.join("f.juv"),
        "def sq(n): n * n\n\
         def sgn(n):\n    if n >= 0:\n        1\n    else:\n        0 - 1\n\
         def dbl(n):\n    x = n * 2\n    x + 1\n\
         def sh(n):\n    print(\"sh\", n)\n\
         print(sq(6), sgn(-3), sgn(9), dbl(20), sh(7))\n\
         for i in range(9):\n    sq(i)\n    sgn(i)\n    dbl(i)\n    sh(i)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    // sq + sgn + dbl cristallisent ; sh (queue `print` = none) non.
    assert!(c_ok && crystal_banner_n(&c_err, 3), "err: {c_err}");
    std::fs::remove_dir_all(&d).ok();
}
