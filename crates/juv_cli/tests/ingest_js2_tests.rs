//! X1-JS v1 — incréments front-end JS : chaînage optionnel `?.`
//! (temporaires `_ocN` via `__walrus` + `IfExp`, accès lenient
//! `.get` : clé absente → `none` ≈ `undefined`), `for..of`
//! destructuré `[k, v]` → `for k, v`, `import` ES réel
//! (`JImport` → `import "m.juv"` + liaisons `_im.x`/`_im.default`).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs2_{}_{}", std::process::id(), tag));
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

/// `?.` + `for..of` destructuré — sortie ≈ node (`none` ≈
/// `undefined`).
#[test]
fn js_optchain_forof_e2e() {
    let d = dir("oc");
    let (code, out, j) = ingest(
        &d,
        "let u = null\n\
         console.log(u?.x)\n\
         let o = {a: {b: 5}}\n\
         console.log(o?.a?.b, o?.a?.c)\n\
         let nul = null\n\
         console.log(nul?.deep?.deep2, \"fin\")\n\
         let arr = [[1, \"x\"], [2, \"y\"]]\n\
         for (const [k, v] of arr) { console.log(k, v) }\n\
         let f = {m: (x) => x * 2}\n\
         console.log(f?.m(21))\n\
         let l = [7, 8]\n\
         console.log(l?.[0], l?.length)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "__walrus(\"_oc0\", u) is none",
        "for k, v in arr:",
        ".get(\"c\")",
        "_oc7[\"m\"](21)",
        "len(_oc9)",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "none\n5 none\nnone fin\n1 x\n2 y\n42\n7 2\n",
        "sortie inattendue"
    );
}

/// `import` ES — `import {a}`/`import * as M`/`import d`
/// (default) → `import "m.juv"` + liaisons `_im.x`.
#[test]
fn js_import_e2e() {
    let d = dir("im");
    std::fs::write(
        d.join("m.juv"),
        "def double(x): return x * 2\npi = 3\ndefault = \"D\"\n",
    )
    .unwrap();
    let (code, out, j) = ingest(
        &d,
        "import { pi } from \"./m.juv\"\n\
         import * as M from \"./m.juv\"\n\
         import q from \"./m.juv\"\n\
         console.log(pi, q, M.pi)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    assert!(out.contains("import \"m.juv\" as _im"), "{out}");
    assert!(out.contains("pi = _im.pi"), "{out}");
    assert!(out.contains("q = _im.default"), "{out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(String::from_utf8_lossy(&r.stdout), "3 D 3\n");
}

/// Refus v0 supplémentaires : `function`/`class` en position
/// d'expression (méthode imbriquée dans un objet).
#[test]
fn js_refus_expr() {
    let d = dir("re");
    for src in [
        "let o = {m: function() { return 1 } }",
        "let x = (function() { return 1 })()",
        "let y = class {}",
    ] {
        let (code, out, _) = ingest(&d, src);
        assert_eq!(code, 2, "devrait refuser `{src}` → {out}");
    }
}
