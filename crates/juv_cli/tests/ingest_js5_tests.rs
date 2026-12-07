//! X1-JS v4 — sémantique JS : `typeof` → `jstype` (noms JS, pas
//! les noms Juv de `type()`), `Number`/`parseFloat` → `jnum`
//! (invalide → NaN, jamais d'erreur), `Boolean(x)` → IfExp
//! truthy, `String` → `str`, `Array.isArray` → `type(x)=="list"`,
//! `JSON.parse/stringify` → `jparse`/`jstr` (parser/dumper JSON
//! maison), `Math.floor/ceil/sqrt/round` → `jint` (float intégral
//! → int, JS n'a qu'un `number`), méthodes composées `slice`/
//! `sort`/`reverse`/`find`/`findIndex`, spread en args de méthode.
//! Écart connu : `typeof null` → "undefined" (Juv `none` couvre
//! null **et** undefined — impossible à distinguer).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs5_{}_{}", std::process::id(), tag));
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

/// Conversions/`typeof` : émission correcte + parité node.
#[test]
fn js_v4_semantics() {
    let d = dir("sem");
    let (code, out, j) = ingest(
        &d,
        "console.log(typeof 1, typeof \"s\", typeof true, typeof {})\n\
         console.log(typeof undefined)\n\
         console.log(String(5), Number(\"4.5\"), Boolean(0), Boolean(\"\"))\n\
         console.log(Number(\"abc\"), Array.isArray([1]), Array.isArray({}))\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "jstype(1)",
        "jnum(\"4.5\")",
        "(true if 0 else false)",
        "type([1]) == \"list\"",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "number string boolean object\nundefined\n5 4.5 false false\nNaN true false\n",
        "sortie inattendue"
    );
}

/// Méthodes/JSON/Math : `slice`→Sub, `sort`/`reverse` mutants,
/// `find`/`findIndex`, `jparse`/`jstr`, `jint`, spread en args.
#[test]
fn js_v4_methods() {
    let d = dir("meth");
    let (code, out, j) = ingest(
        &d,
        "const s = \"Hello World\"\n\
         console.log(s.slice(0, 5), s.indexOf(\"o\"))\n\
         const a = [3, 1, 2]\n\
         a.sort()\n\
         console.log(a, a.reverse(), a.slice(1))\n\
         console.log(Math.floor(4.7), Math.sqrt(9), Math.max(...a))\n\
         console.log(a.find(x => x > 1), a.findIndex(x => x > 1))\n\
         const j2 = JSON.parse(\"{\\\"a\\\": 1}\")\n\
         console.log(j2.a, JSON.stringify({x: 1}))\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "s[0:5]",
        "sort(a)",
        "reverse(a)",
        "jint(floor(4.7))",
        "max(*a)",
        "jint(sqrt(9))",
        "jparse(",
        "jstr(",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "Hello 4\n[1, 2, 3] [3, 2, 1] [2, 1]\n4 3 3\n3 0\n1 {\"x\":1}\n",
        "sortie inattendue"
    );
}

/// Map/Set → dict/set, `() => {}` zéro-param, `padStart`→repeat,
/// `flat`→reduce, `map((v,i)=>)`→enumerate-comp, `parseInt` base,
/// `toString(base)`→`jradix`, `toFixed`→`jfixed`, `.size`→`len`.
#[test]
fn js_v4_colls() {
    let d = dir("coll");
    let (code, out, j) = ingest(
        &d,
        "const m = new Map()\n\
         m.set(\"a\", 1)\n\
         console.log(m.get(\"a\"), m.has(\"b\"), m.size)\n\
         const st = new Set([1, 2, 2])\n\
         st.add(4)\n\
         console.log(st.size, st.has(4))\n\
         const inc = () => { n0 = 1 }\n\
         inc()\n\
         console.log(\"abc\".padStart(6, \"*\"), [1, [2, 3]].flat())\n\
         console.log(parseInt(\"ff\", 16), (255).toString(16), (3.14159).toFixed(2))\n\
         console.log([1, 2, 3].map((v, i) => v + i))\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "m = {}",
        "update(m, {\"a\": 1}) is none",
        "set([1, 2, 2])",
        "jpint(\"ff\", 16)",
        "jradix(255, 16)",
        "jfixed(3.14159, 2)",
        "for i, v in enumerate([1, 2, 3])",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1 false 1\n3 true\n***abc [1, 2, 3]\n255 ff 3.14\n[1, 3, 5]\n",
        "sortie inattendue"
    );
}


