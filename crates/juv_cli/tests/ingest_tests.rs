//! X1 — homegrown Python parser: `juv ingest` without `python`
//! installed (indent-aware lexer + Pratt → Json pyast → .juv).
//! Covers exprs, stmts, match, quirks (`**kw`→`=kw`, `as`→name).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ing_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest f.py` → contents of `f.juv` (and CLI output).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String) {
    let f = dir.join("t.py");
    std::fs::write(&f, src).unwrap();
    let o = Command::new(juv())
        .args(["ingest", f.to_str().unwrap()])
        .output()
        .unwrap();
    let j = f.with_extension("juv");
    let body = if j.exists() {
        std::fs::read_to_string(&j).unwrap()
    } else {
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    (o.status.code().unwrap_or(-1), body)
}

/// Expressions + statements de base.
#[test]
fn maison_exprs_stmts() {
    let d = dir("basic");
    let (code, out) = ingest(
        &d,
        "x = 1\n\
         y = x * 2 + 3 ** 2\n\
         z = [v * 2 for v in range(3) if v > 0]\n\
         s = f\"v={x}\"\n\
         def f(a, b=2, *r, **k):\n\
         \x20   return a + b\n\
         if x > 0:\n\
         \x20   y += 1\n\
         elif x == 0:\n\
         \x20   pass\n\
         else:\n\
         \x20   del y\n\
         for i, j in items:\n\
         \x20   continue\n\
         with open(\"f\") as fh:\n\
         \x20   use(fh)\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "x = 1",
        "def f(a, b=2, *r, **k):",
        "if (x > 0):",
        "elif (x == 0):",
        "for i, j in items:",
        "with read_file(\"f\") as fh:",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
}

/// `import os` droppé mais les appels `os.*` usuels mappent
/// vers les builtins (issue #15 — `os.walk` → `walk`).
#[test]
fn os_calls_map_to_builtins() {
    let d = dir("osmap");
    let (code, out) = ingest(
        &d,
        "import os\n\
         for root, dirs, files in os.walk(\".\"):\n\
         \x20   print(root)\n\
         if os.path.exists(\"f\"):\n\
         \x20   os.remove(\"f\")\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in ["walk(\".\")", "exists(\"f\")", "rm(\"f\")"] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    assert!(
        !out.contains("os.walk") && !out.contains("os.remove"),
        "os.* leaked:\n{out}"
    );
}

/// `match`/`case`: soft keyword, kwd/sequence/guard patterns.
#[test]
fn maison_match() {
    let d = dir("match");
    let (code, out) = ingest(
        &d,
        "match cmd:\n\
         \x20   case \"quit\":\n\
         \x20       stop()\n\
         \x20   case Point(x=0, y=y) if y > 0:\n\
         \x20       up(y)\n\
         \x20   case [a, *rest]:\n\
         \x20       go(a)\n\
         \x20   case _:\n\
         \x20       other()\n\
         match = 5\n\
         print(match)\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    assert!(out.contains("isinstance(_mcls, Point)"), "{out}");
    assert!(out.contains("case [a, *rest]:"), "{out}");
    assert!(out.contains("match = 5"), "{out}");
}

/// `from m import x` — les noms sont LIÉS (N48) : module mappé
/// → builtin/valeur juv, `as` honoré.
#[test]
fn from_imports_bind() {
    let d = dir("from");
    let (code, out) = ingest(
        &d,
        "from math import sqrt, pi as p\n\
         from os.path import join\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in ["sqrt = sqrt", "p = 3.141592653589793", "join = join_path"] {
        assert!(out.contains(want), "missing `{want}`:\n{out}");
    }
}

/// Clean English errors: `except*`, complex, bytes.
#[test]
fn maison_refus_propre() {
    let d = dir("err");
    for (src, _want) in [
        ("try:\n    a()\nexcept* E:\n    b()\n", "except*"),
        ("x = 1j\n", ""),
        ("b = b\"k\"\n", ""),
        ("from math import *\n", ""),
        ("from math import tno\n", ""),
    ] {
        let (code, out) = ingest(&d, src);
        assert_eq!(code, 2, "should refuse: {src} → {out}");
    }
}
