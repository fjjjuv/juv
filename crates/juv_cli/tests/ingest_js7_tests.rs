//! X1-JS v7 — séparateurs numériques `1_000`/`0xFF_F`, opérateur
//! virgule `(a, b)` → `jseq` (+ assign-walrus `cexpr`),
//! `arguments` → `*arguments` + prologue `jget`, `a[i]` lecture
//! → `jget` (hors-limites/absent → none = `undefined`).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs7_{}_{}", std::process::id(), tag));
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

/// `1_000`/`0xFF_F`, `(a+=5, a*2)`/`(a=3, a+1)` walrus, `arguments`
/// (défauts+rest), `arr[OOB]`/`arr[-1]` → none, `o[k]` dict/objet.
#[test]
fn js_v7_seq_arguments() {
    let d = dir("seq");
    let (code, out, j) = ingest(
        &d,
        "let n = 1_000_000\n\
         console.log(n, 0xFF_F)\n\
         let a = 0, b\n\
         b = (a += 5, a * 2)\n\
         let c = (a = 3, a + 1)\n\
         console.log(a, b, c)\n\
         function f() { console.log(arguments.length, arguments[0], arguments[2]) }\n\
         f(1, 2, 3)\n\
         f(9)\n\
         function g(x, y = 5, ...r) { console.log(x, y, r, arguments.length) }\n\
         g(1, 2, 3, 4)\n\
         g(7)\n\
         let arr = [10, 20]\n\
         console.log(arr[0], arr[5], arr[-1])\n\
         let o = {}\n\
         o[\"k\"] = 8\n\
         console.log(o.k, o[\"k\"])\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "b = jseq(",
        "def f(*arguments):",
        "x = jget(arguments, 0)",
        "r = arguments[2:]",
        "jget(arr, 5)",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1000000 4095\n3 10 4\n3 1 3\n1 9 none\n1 2 [3, 4] 4\n7 5 [] 1\n\
         10 none none\n8 8\n",
        "sortie inattendue"
    );
}
