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
/// int/float/str/list calls: results marshalled correctly.
#[test]
fn foreign_calls_native_symbols() {
    if !have_cc() {
        return;
    }
    let d = dir("a");
    let lib = make_lib(&d);
    std::fs::write(
        d.join("f.juv"),
        format!(
            "foreign \"{lib}\": add2(a, b) -> int\n\
             foreign \"{lib}\": halfb(x) -> float\n\
             foreign \"{lib}\": greet() -> str\n\
             foreign \"{lib}\": count(p) -> int\n\
             foreign \"{lib}\": first3(p, d) -> int\n\
             print(add2(3, 4), halfb(7.0), greet())\n\
             print(count([5, 6, 7]), first3([10, 20, 30], 5))\n"
        ),
    )
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "f.juv"]);
    assert!(ok, "run: {err}");
    // count([5,6,7]) → len 3 ; first3([10,20,30], 5) → p[1]+5 = 10+5
    assert_eq!(out, "7 3.5 salut C\n3 15\n");
    std::fs::remove_dir_all(&d).ok();
}

/// N55 — wasm Tag section emitted AFTER Global: juv tolerates it,
/// browsers (V8) reject the module → loud stderr warning (EN here).
#[test]
fn wasm_tag_after_global_warns() {
    let d = std::env::temp_dir().join(format!("jwtag{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let w = d.join("t.wasm");
    let mut m = b"\x00asm\x01\x00\x00\x00".to_vec();
    let mut sec = |id: u8, p: &[u8]| {
        m.push(id);
        m.push(p.len() as u8);
        m.extend_from_slice(p);
    };
    sec(1, &[0x01, 0x60, 0x01, 0x7f, 0x01, 0x7f]); // (i32)->i32
    sec(3, &[0x01, 0x00]);
    sec(6, &[0x01, 0x7f, 0x00, 0x41, 0x00, 0x0b]); // global i32 = 0
    sec(13, &[0x01, 0x00, 0x00]);                  // tag AFTER -> warn
    sec(7, &[0x01, 0x03, b'r', b'u', b'n', 0x00, 0x00]);
    sec(10, &[0x01, 0x04, 0x00, 0x20, 0x00, 0x0b]);// local.get 0
    std::fs::write(&w, m).unwrap();
    let wp = w.display().to_string().replace('\\', "/");
    std::fs::write(
        d.join("t.juv"),
        format!("foreign \"wasm:{wp}\": run(x) -> int\nprint(run(7))\n"),
    )
    .unwrap();
    let (out, err, _) = run(&d, &["run", "t.juv"]);
    assert!(err.contains("Tag"), "no warning:\n{err}");
    assert_eq!(out.trim(), "7");
    std::fs::remove_dir_all(&d).ok();
}
