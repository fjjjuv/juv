//! E2E C codegen — extensions du sous-ensemble : littéral dict
//! en position expression + conversions `str`/`int`/`float` +
//! `juv_main` natif (programme entier, top-level inclus).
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
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_cgen2_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `juv_main` natif : top-level `for`+dict literal+`str()`+concat
/// + `d[k]` + `len` — le programme ENTIER tourne en C (zéro
/// dispatch). Parité stricte avec l'interpréteur.
#[test]
fn main_native_dict_str() {
    if !have_cc() {
        return;
    }
    let d = dir("main");
    std::fs::write(
        d.join("f.juv"),
        "total = 0\nfor i in range(50):\n    d = {\"a\": i, \"b\": i * 2}\n    total = total + d[\"a\"] + d[\"b\"]\n    s = str(i) + \"x\"\n    total = total + len(s)\nprint(total)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted: {c_err}");
    assert!(c_ok, "err: {c_err}");
    std::fs::remove_dir_all(&d).ok();
}

/// Littéral dict DANS une fn compilée (position expression,
/// pas juste `return`) + `str()` et `int()` en natif.
#[test]
fn dict_lit_in_fn_and_conv() {
    if !have_cc() {
        return;
    }
    let d = dir("dlit");
    std::fs::write(
        d.join("f.juv"),
        "def score(k):\n    d = {\"lo\": 10, \"hi\": 42, k: 7}\n    return d[\"lo\"] + d[\"hi\"]\n\
         def tag(n):\n    s = str(n) + \"!\"\n    return len(s)\n\
         def widen(x):\n    return int(x * 2.9) + int(true) + float(3)\n\
         for i in range(9):\n    score(\"zz\")\n    score(\"hi\")\n    tag(17)\n    widen(1.0)\n\
         print(score(\"zz\"), score(\"hi\"), tag(17), widen(1.0))\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted: {c_err}");
    assert!(c_ok, "err: {c_err}");
    assert!(c_out.contains("52 17 3 6.0"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Deux vars str issues de concat séparées : la seconde ne doit
/// PAS écraser la première (arena-persistant, ex-bug juv_sb).
#[test]
fn str_vars_persist_across_concats() {
    if !have_cc() {
        return;
    }
    let d = dir("sp");
    std::fs::write(
        d.join("f.juv"),
        "def both(a, b):\n    x = str(a) + \"_a\"\n    y = str(b) + \"_b\"\n    return len(x + y)\n\
         for i in range(9):\n    both(11, 222)\nprint(both(11, 222))\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted: {c_err}");
    assert!(c_ok, "err: {c_err}");
    assert!(c_out.contains("9"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}
