//! X1-JS v3 — `delete` (member → `del(o,k) is none` boolean;
//! literal index → `a[i] = none`, JS hole; `delete x` → false),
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

/// `delete`: member → `del` boolean, index → `none` hole,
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
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "jdel(o, \"a\") is none",
        "jdel(arr, 0) is none",
        "print(false)",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "true false {}\n3 none\nfalse\n",
        "unexpected output"
    );
}

/// `${}` templates: strings/nested in `${}` (`skip_str` bug
/// — the `}` after a quote was skipped), multiline → `\n` re-escaped,
/// `f"`/`f'` quotes alternated by depth.
#[test]
fn js_v3_tpl() {
    let d = dir("tpl");
    let (code, out, j) = ingest(
        &d,
        "const n = \"world\"\n\
         const x = 5\n\
         console.log(`hi ${n}, ${x + 1} !`)\n\
         console.log(`nested ${`in-${x}`} end`)\n\
         const m = `multi\nline ${x}`\n\
         console.log(m)\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    assert!(out.contains("f'in-{x}'"), "nested template expected in:\n{out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "hi world, 6 !\nnested in-5 end\nmulti\nline 5\n",
        "unexpected output"
    );
}

/// `o?.k = v` → refused at ingest (SyntaxError in node).
#[test]
fn js_v3_opt_assign_refus() {
    let d = dir("opta");
    for src in ["o?.k = 5", "o?.k += 1", "o?.k++"] {
        let (code, out, _) = ingest(&d, src);
        assert_eq!(code, 2, "should refuse `{src}` → {out}");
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
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "update(t, dmerge({\"b\": 2}, {\"c\": 3})) is none",
        "import \"math.juv\" as _im",
        "_im.pi",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv())
        .args(["run", j.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1 2 3 same\n3\n",
        "unexpected output"
    );
}
