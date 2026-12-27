//! X1-JS — front-end JavaScript de `juv ingest` : `jsp::file`
//! produces the same Python-AST Json as `pyp::file` → same
//! `stmt::stmts` emitter. Covers functions/classes, C-style for
//! (→ `range` if canonical, → desugared while otherwise), for-of,
//! switch → match, try/catch/finally, arrows → Lambda/Fn,
//! `.forEach` → loop, builtin renames — and the v0 refusals.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.js` → contents of `t.juv` (or stderr on failure).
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

/// Expected `juv run t.juv` output — reference: same corpus
/// sous `node` (format de liste Juv `[a, b]` ≈ `[ a, b ]` node).
#[test]
fn js_corpus_e2e() {
    let d = dir("e2e");
    let (code, out, j) = ingest(
        &d,
        "function fib(n) { if (n < 2) return n; return fib(n-1) + fib(n-2) }\n\
         console.log(\"fib(15)=\", fib(15))\n\
         for (let i = 0; i < 4; i++) { console.log(\"i\", i) }\n\
         let arr = [1, 2, 3]; arr.push(4)\n\
         console.log(arr.length, arr.join(\"-\"), arr.map(v => v * 3))\n\
         let s = 0\n\
         for (const v of arr) { s += v }\n\
         console.log(\"sum\", s)\n\
         const o = {a: 1, b: 2}\n\
         console.log(o.a + o[\"b\"])\n\
         arr.forEach(v => console.log(\"fe\", v))\n\
         let x = 10\n\
         if (x > 5) { console.log(\"big\") } else if (x > 2) { console.log(\"mid\") } else { console.log(\"tiny\") }\n\
         switch (x) { case 1: console.log(\"one\"); break; case 10:\n\
         \x20   console.log(\"ten\"); break; default: console.log(\"other\") }\n\
         try { throw \"e1\" } catch (e) { console.log(\"caught\", e) }\n\
         \x20   finally { console.log(\"fin\") }\n\
         const f = (a, b) => a * b\n\
         console.log(\"lam\", f(6, 7))\n\
         class P { constructor(n) { this.n = n } get() { return this.n } }\n\
         let p = new P(9)\n\
         console.log(p.get(), 1 ? \"yes\" : \"no\", 7 % 3, 2 ** 8, \"ab\" + \"cd\", true && false)\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "def fib(n):", "for i in range(0, 4):", "push(arr, 4)",
        "for v in arr:", "match x:", "case _:", "except e:",
        "finally:", "class P:", "def init(self, n):", "p = P(9)",
        "jget(o, \"b\")", "elif (x > 2):",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    let got = String::from_utf8_lossy(&r.stdout);
    assert_eq!(
        got,
        "fib(15)= 610\ni 0\ni 1\ni 2\ni 3\n4 1-2-3-4 [3, 6, 9, 12]\n\
         sum 10\n3\nfe 1\nfe 2\nfe 3\nfe 4\nbig\nten\ncaught e1\nfin\n\
         lam 42\n9 yes 1 256 abcd false\n",
        "unexpected output"
    );
}

/// Clean v0 refusals: assign on `?.` (labels/`static {}`
/// supported since v13/v14 ; block arrows hoisted since B27 —
/// `f = (a) => { return a }` → lambda, multi-statement → `def`).
#[test]
fn js_refus() {
    let d = dir("err");
    for src in [
        "o?.x = 1",
    ] {
        let (code, out, _) = ingest(&d, src);
        assert_eq!(code, 2, "should refuse `{src}` → {out}");
    }
    // B27 : bloc à un seul `return` → Lambda ; multi-instructions
    // → `def _fa1` hissée.
    let (_, out, _) = ingest(&d, "f = (a) => { return a }");
    assert!(out.contains("lambda a: a"), "{out}");
    let (_, out, _) = ingest(
        &d,
        "let g = (a) => { let y = a * 2; return y + 1 }",
    );
    assert!(out.contains("def g(a):"), "{out}");
    let (_, out, _) = ingest(
        &d,
        "xs.map((a) => { let y = a * 2; return y })",
    );
    assert!(out.contains("def _fa1"), "{out}");
}

/// v14 : `function` en valeur d'objet + IIFE `(function(){})()`
/// (desugared via hoisted `def` — anonymous class `_O_`/`_I_`).
#[test]
fn js_expr_fn() {
    let d = dir("re");
    let (code, out, j) = ingest(
        &d,
        "let o = {m: function() { return 1 } }
         console.log(o.m())
         let x = (function() { return 7 })()
         console.log(x)
",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run failed: {:?}", r);
    assert_eq!(String::from_utf8_lossy(&r.stdout), "1
7
");
}

/// `while`/`do…while`/`for(;;)` non-canonical → desugarings.
#[test]
fn js_while_desugar() {
    let d = dir("w");
    let (code, out, j) = ingest(
        &d,
        "let i = 0\n\
         while (i < 3) { i += 1 }\n\
         do { i -= 1 } while (i > 0)\n\
         for (i = 3; i > 0; i = i - 1) { console.log(i) }\n\
         console.log(\"done\", i)\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    assert!(out.contains("while true:"), "do→while : {out}");
    assert!(out.contains("while (i > 0):"), "for→while : {out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&r.stdout), "3\n2\n1\ndone 0\n");
}
