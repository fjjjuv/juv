//! X1-JS v2 — assignations logiques `||=`/`&&=`/`??=` (repliées en
//! `IfExp` car `or`/`and` Juv → bool, pas la valeur), `function*`/
//! `yield`/`yield*` → `def` + `yield` (et `for _y in v: yield _y`),
//! `for ({k, j: n} of os)` → `for _e in os: n = _e["j"] …`.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs3_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.js` → contenu de `t.juv` (ou stderr si échec).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.js");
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
    (o.status.code().unwrap_or(-1), body, j)
}

/// `||=`/`&&=`/`??=` → `IfExp` (valeur, pas bool) ; `function*` +
/// `yield`/`yield*` → générateur Juv ; `for ({k} of os)` destructuré.
#[test]
fn js_v2_gen() {
    let d = dir("v2");
    let (code, out, j) = ingest(
        &d,
        "let x = null\n\
         x ??= 7\n\
         x ||= 9\n\
         let y = 1\n\
         y &&= 5\n\
         console.log(x, y)\n\
         function* gen() { yield 1; yield* [3, 4] }\n\
         for (const v of gen()) { console.log(\"g\", v) }\n\
         for (const {q, r: s} of [{q: 10, r: 20}]) { console.log(q, s) }\n\
         let z = 4\n\
         z &&= z * 10\n\
         console.log(z)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "x = (x if (x is not none) else 7)",
        "x = (9 if not (x) else x)",
        "y = (5 if not (not (y)) else y)",
        "yield 1",
        "for _y in [3, 4]:",
        "for _e in ",
        "q = jget(_e, \"q\")",
        "s = jget(_e, \"r\")",
        "z = ((z * 10) if not (not (z)) else z)",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "7 5\ng 1\ng 3\ng 4\n10 20\n40\n",
        "sortie inattendue"
    );
}

/// Spread `{...o}` → `dmerge` (dict frais), `[...a]`/`f(...a)` →
/// `*`, `catch {}` nu, `if(x){y} stmt` sur une ligne (ASI post-`}`).
#[test]
fn js_v2_spread() {
    let d = dir("spread");
    let (code, out, j) = ingest(
        &d,
        "const ext = {...{a: 1, b: 2}, b: 9, c: 3}\n\
         const solo = {...{x: 5}}\n\
         console.log(ext.a, ext.b, ext.c, solo.x)\n\
         const arr = [1, ...[2, 3], 4]\n\
         console.log(arr.length)\n\
         function sum(...ns) { let t = 0; for (const n of ns) { t += n } return t }\n\
         console.log(sum(1, 2, 3), sum(...[4, 5, 6]))\n\
         try { null.x } catch { console.log(\"caught\") }\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "ext = dmerge({\"a\": 1, \"b\": 2}, {\"b\": 9, \"c\": 3})",
        "solo = dmerge({\"x\": 5})",
        "arr = [1, *[2, 3], 4]",
        "def sum(*ns):",
        "sum(*[4, 5, 6])",
        "except:",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1 9 3 5\n4\n6 15\ncaught\n",
        "sortie inattendue"
    );
}

/// `a || b`/`a && b` en valeur → `IfExp` (répare aussi le chemin
/// Python : `x = a or b` gardait un bool).
#[test]
fn js_v2_boolop_valeur() {
    let d = dir("boolop");
    let (code, out, j) = ingest(
        &d,
        "let a = \"\"\n\
         let b = \"fallback\"\n\
         console.log(a || b, a && b, 0 || \"z\", 1 && \"w\")\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "fallback  z w\n",
        "sortie inattendue"
    );
}
