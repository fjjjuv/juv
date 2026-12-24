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

/// Dicts/sets natifs : `dict<int|str,int|float>` → buffer paires
/// `[err|len|cap | k0,v0,…]` (`d[k]`/`d[k]=v` + insertion/`in`/`len`/
/// `for k`/`for k,v` + write-back), `set<int>`/`set<str>` → buffer
/// sorted (`in`/`for`/`len`, read-only). Dict sig with comma
/// interne : `parse_sig` split au niveau top uniquement.
#[test]
fn dict_set_compile_native() {
    if !have_cc() {
        return;
    }
    let d = dir("ds");
    std::fs::write(
        d.join("f.juv"),
        "def sum_ii(d):\n    t = 0\n    for k, v in d:\n        t += v\n    return t\n\
         def get_ii(d, k):\n    return d[k]\n\
         def inc_ii(d, k):\n    if k in d:\n        d[k] = d[k] + 1\n    else:\n        d[k] = 1\n    return d[k]\n\
         def sum_si(d):\n    t = 0\n    for k, v in d:\n        t += v\n    return t\n\
         def has_i(s, x):\n    return x in s\n\
         def sum_i(s):\n    t = 0\n    for x in s:\n        t += x\n    return t\n\
         def fill(d, n):\n    for i in range(n):\n        d[i] = i * 2\n    return len(d)\n\
         d1 = {3: 30, 1: 10, 2: 20}\nd2 = {\"b\": 2, \"a\": 1}\ns1 = {3, 1, 2}\nd4 = {}\n\
         for i in range(9):\n    sum_ii(d1)\n    get_ii(d1, 2)\n    inc_ii(d1, 5)\n    sum_si(d2)\n    has_i(s1, 2)\n    has_i(s1, 9)\n    sum_i(s1)\n    fill(d4, 200)\n\
         print(sum_ii(d1), get_ii(d1, 2), inc_ii(d1, 5))\n\
         print(sum_si(d2), has_i(s1, 2), has_i(s1, 9), sum_i(s1))\n\
         print(len(d4), d4[199])\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    assert!(c_out.contains("69 20 10"), "out: {c_out}");
    assert!(c_out.contains("3 true false 6"), "out: {c_out}");
    assert!(c_out.contains("200 398"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Collection returns: `return {k: v}` / `{e}` literals
/// (buffer `juv_rb` → dict/set Juv) + passthrough `return d`
/// of a dict param (input buffer ptr → fresh dict).
#[test]
fn ret_collections_native() {
    if !have_cc() {
        return;
    }
    let d = dir("retc");
    std::fs::write(
        d.join("f.juv"),
        "def mk_d():\n    return {1: 10, 2: 20}\n\
         def mk_df():\n    return {1: 1.5, 9: 9.5}\n\
         def mk_ds():\n    return {\"a\": 7}\n\
         def mk_s():\n    return {4, 5, 6}\n\
         def mk_ss():\n    return {\"x\", \"y\"}\n\
         def swap(d):\n    d[9] = 99\n    return d\n\
         def mk_bad():\n    return {1: 10, \"a\": 2}\n\
         for i in range(10):\n    a = mk_d()\n    b = mk_df()\n    c = mk_ds()\n    e = mk_s()\n    f = mk_ss()\n    h = swap({0: 1})\n    z = mk_bad()\n\
         print(a[1], a[2], b[9], c[\"a\"])\n\
         print(len(e), 5 in e, \"x\" in f, h[9], z[\"a\"])\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "native output != interpreted");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    assert!(c_out.contains("10 20 9.5 7"), "out: {c_out}");
    assert!(c_out.contains("3 true true 99 2"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}
