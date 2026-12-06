//! X1 — parseur Python maison : `juv ingest` sans `python`
//! installé (lexer indent-aware + Pratt → Json pyast → .juv).
//! Couvre exprs, stmts, match, quirks (`**kw`→`=kw`, `as`→nom).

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

/// `ingest f.py` → contenu de `f.juv` (et sortie CLI).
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
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "x = 1",
        "def f(a, b=2, *r, **k):",
        "if (x > 0):",
        "elif (x == 0):",
        "for [i, j] in items:",
        "with open(\"f\") as fh:",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
}

/// `match`/`case` : soft keyword, patterns kwd/séquence/garde.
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
    assert_eq!(code, 0, "ingest échoue : {out}");
    assert!(out.contains("isinstance(_mcls, Point)"), "{out}");
    assert!(out.contains("case [a, *rest]:"), "{out}");
    assert!(out.contains("match = 5"), "{out}");
}

/// Erreurs françaises propres : `except*`, complexe, bytes.
#[test]
fn maison_refus_propre() {
    let d = dir("err");
    for (src, _want) in [
        ("try:\n    a()\nexcept* E:\n    b()\n", "except*"),
        ("x = 1j\n", ""),
        ("b = b\"k\"\n", ""),
    ] {
        let (code, out) = ingest(&d, src);
        assert_eq!(code, 2, "devrait refuser : {src} → {out}");
    }
}
