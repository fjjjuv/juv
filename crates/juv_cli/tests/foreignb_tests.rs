//! E2E `foreign` (B8): Juv declares a symbol from a C lib compiled
//! on the fly — dynamic marshalling (int/float/str/list<int>).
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

fn cc() -> &'static str {
    for c in ["cc", "gcc", "clang"] {
        if Command::new(c)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return match c {
                "cc" => "cc",
                "gcc" => "gcc",
                _ => "clang",
            };
        }
    }
    "cc"
}

fn run(dir: &std::path::Path, args: &[&str]) -> (String, String, bool) {
    let o = Command::new(juv())
        .args(args)
        .current_dir(dir)
        .env("JUV_LANG", "en")
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_foreign_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Lib de test : add2 (int), halfb (float bits), greet (char*),
/// count (buffer [len|data]), plus3 (ret int).
const TLIB: &str = r#"
#include <stdint.h>
#include <string.h>
int64_t add2(int64_t a, int64_t b) { return a + b; }
int64_t halfb(int64_t b) { double x; memcpy(&x, &b, 8); x /= 2.0; memcpy(&b, &x, 8); return b; }
const char* greet(void) { return "salut C"; }
int64_t count(int64_t p) { return ((int64_t*)p)[0]; }
int64_t first3(int64_t p, int64_t d) { return ((int64_t*)p)[1] + d; }
int64_t sum64(int64_t p, int64_t n) { int64_t s = 0; for (int64_t i = 0; i < n; i++) s += ((int64_t*)p)[i]; return s; }
int64_t fsum64(int64_t p, int64_t n) { double s = 0.0; int64_t r; for (int64_t i = 0; i < n; i++) s += ((double*)p)[i]; memcpy(&r, &s, 8); return r; }
"#;

fn make_lib(d: &std::path::Path) -> String {
    std::fs::write(d.join("tlib.c"), TLIB).unwrap();
    let ext = if cfg!(windows) { "dll" } else { "so" };
    let out = d.join(format!("tlib.{ext}"));
    let st = Command::new(cc())
        .args(["-O2", "-shared", "-o"])
        .arg(&out)
        .arg(d.join("tlib.c"))
        .output()
        .unwrap();
    assert!(st.status.success(), "cc: {:?}", st);
    format!("tlib.{ext}")
}
/// Clean errors: missing lib, missing symbol, wrong arity,
/// non-passable type — messages in English, no crash.
#[test]
fn foreign_errors_are_clean() {
    if !have_cc() {
        return;
    }
    let d = dir("b");
    let lib = make_lib(&d);
    std::fs::write(
        d.join("nolib.juv"),
        "foreign \"absent.dll\": f(x) -> int\nprint(f(1))\n",
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "nolib.juv"]);
    assert!(!ok && err.contains("library not found"), "{err}");

    std::fs::write(
        d.join("nosym.juv"),
        format!("foreign \"{lib}\": inexistant(x) -> int\nprint(1)\n"),
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "nosym.juv"]);
    assert!(!ok && err.contains("missing from"), "{err}");

    std::fs::write(
        d.join("arity.juv"),
        format!("foreign \"{lib}\": add2(a, b) -> int\nprint(add2(1))\n"),
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "arity.juv"]);
    assert!(!ok && err.contains("expected 2 args"), "{err}");

    std::fs::write(
        d.join("badty.juv"),
        format!(
            "foreign \"{lib}\": add2(a, b) -> int\nprint(add2({{1: 2}}, 3))\n"
        ),
    )
    .unwrap();
    let (_, err, ok) = run(&d, &["run", "badty.juv"]);
    assert!(!ok && err.contains("not FFI-passable"), "{err}");
    std::fs::remove_dir_all(&d).ok();
}
