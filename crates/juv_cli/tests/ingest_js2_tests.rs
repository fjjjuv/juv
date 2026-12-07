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

/// `++/--` expr (walrus ±1, old value), `>>>`→`ushr`, bitwise
/// → builtins `band/bor/bxor/bnot/shl/shr`, `void`→none,
/// `async`/`await`→sync, `export`→decl/`default`, `x|=n`→`bor`.
#[test]
fn js_incr3_e2e() {
    let d = dir("b3");
    let (code, out, j) = ingest(
        &d,
        "let i = 0\n\
         console.log(++i, i++, i, --i)\n\
         let a = -8\n\
         console.log(a >>> 1, a >> 1, 5 & 3, 4 | 2, 6 ^ 3, ~5, 1 << 3)\n\
         console.log(void 0)\n\
         async function af(x) { return await x + 1 }\n\
         console.log(af(9))\n\
         let arr = [3, 4, 5]; let k = 1\n\
         console.log(arr[k++], k)\n\
         let x = 12; x |= 6; x &= 10; x <<= 1; x >>>= 1\n\
         console.log(x)\n\
         export function g() { return 7 }\n\
         export const c = 8\n\
         export default \"DD\"\n\
         console.log(g(), c, default)\n\
         for (let n = 0; n < 3; n++) { console.log(\"f\", n) }\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "__walrus(\"i\", (i + 1))", "ushr(a, 1)", "shr(a, 1)",
        "band(5, 3)", "bor(4, 2)", "bxor(6, 3)", "bnot(5)", "shl(1, 3)",
        "x = bor(x, 6)", "x = ushr(x, 1)", "default = \"DD\"",
        "for n in range(0, 3):",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1 1 2 1\n2147483644 -4 1 6 5 -6 8\nnone\n10\n4 2\n10\n7 8 DD\nf 0\nf 1\nf 2\n",
        "sortie inattendue"
    );
}
