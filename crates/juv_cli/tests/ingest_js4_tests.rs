//! X1-JS v3 — `delete` (membre → `del(o,k) is none` booléen ;
//! index littéral → `a[i] = none`, trou JS ; `delete x` → false),
//! refus d'assignation sur `?.` (comme node), `Object.assign`
//! valeur-correcte (`(t if update(t, s) is none else t)`),
//! `export * from 'm'` → `import … as _im`.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs4_{}_{}", std::process::id(), tag));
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

/// `delete` : membre → `del` booléen, index → trou `none`,
/// `delete x` → `false` (non-strict).
#[test]
fn js_v3_delete() {
    let d = dir("del");
    let (code, out, j) = ingest(
        &d,
        "const o = {a: 1}\n\
         console.log(delete o.a, \"a\" in o, o)\n\
         const arr = [1, 2, 3]\n\
         delete arr[0]\n\
         console.log(arr.length, arr[0])\n\
         let x = 0\n\
         console.log(delete x)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "jdel(o, \"a\") is none",
        "jdel(arr, 0) is none",
        "print(false)",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "true false {}\n3 none\nfalse\n",
        "sortie inattendue"
    );
}

/// Gabarits `${}` : chaînes/imbriqués dans `${}` (bug `skip_str`
/// — le `}` après quote était sauté), multiligne → `\n` rééchappé,
/// quotes `f"`/`f'` alternées par profondeur.
#[test]
fn js_v3_tpl() {
    let d = dir("tpl");
    let (code, out, j) = ingest(
        &d,
        "const n = \"monde\"\n\
         const x = 5\n\
         console.log(`salut ${n}, ${x + 1} !`)\n\
         console.log(`imbriqué ${`in-${x}`} fin`)\n\
         const m = `multi\nligne ${x}`\n\
         console.log(m)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    assert!(out.contains("f'in-{x}'"), "gabarit imbriqué attendu dans :\n{out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "salut monde, 6 !\nimbriqué in-5 fin\nmulti\nligne 5\n",
        "sortie inattendue"
    );
}

/// `o?.k = v` → refus à l'ingest (SyntaxError chez node).
#[test]
fn js_v3_opt_assign_refus() {
    let d = dir("opta");
    for src in ["o?.k = 5", "o?.k += 1", "o?.k++"] {
        let (code, out, _) = ingest(&d, src);
        assert_eq!(code, 2, "devrait refuser `{src}` → {out}");
        assert!(
            out.contains("?.") || out.contains("assign"),
            "message inattendu : {out}"
        );
    }
}

/// `Object.assign(t, s…)` → `update` + valeur t ; `export *` →
/// `import … as _im` (namespace module → `Attr`).
#[test]
fn js_v3_assign_export() {
    let d = dir("ae");
    std::fs::write(d.join("math.juv"), "pi = 3\n").unwrap();
    let (code, out, j) = ingest(
        &d,
        "const t = {a: 1}\n\
         const r = Object.assign(t, {b: 2}, {c: 3})\n\
         console.log(t.a, t.b, t.c, r === t ? \"same\" : \"diff\")\n\
         export * from './math.juv'\n\
         console.log(_im.pi)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "update(t, dmerge({\"b\": 2}, {\"c\": 3})) is none",
        "import \"math.juv\" as _im",
        "_im.pi",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv())
        .args(["run", j.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1 2 3 same\n3\n",
        "sortie inattendue"
    );
}
