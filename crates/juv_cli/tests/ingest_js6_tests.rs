//! X1-JS v5 — corps sans accolades : `if (x) stmt`, `else` après
//! `;` (`if (x) y(); else z()`), `do stmt; while`, `for(;;) stmt`,
//! `?.[` index optionnel (déjà couvert — non-régression).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs6_{}_{}", std::process::id(), tag));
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

/// Corps nus : if/else `;`-séparé, do sans `{}`, for sans `{}`.
#[test]
fn js_v5_bare_bodies() {
    let d = dir("bare");
    let (code, out, j) = ingest(
        &d,
        "let x = 5\n\
         if (x > 3) console.log(\"big\")\n\
         else console.log(\"small\")\n\
         if (x > 10) console.log(\"huge\"); else console.log(\"nothuge\")\n\
         for (let i = 0; i < 2; i++) console.log(\"i\", i)\n\
         do console.log(\"do\"); while (x < -1)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "if (x > 3):",
        "else:",
        "for i in range(0, 2):",
        "while true:",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "big\nnothuge\ni 0\ni 1\ndo\n",
        "sortie inattendue"
    );
}

/// v6 : mutations de liste (`shift/splice/fill/lastIndexOf`),
/// `Object.fromEntries/hasOwn`, `Math.trunc/hypot`, `replace`
/// (1ʳᵉ) vs `replaceAll`, destructuring `{k = d}`, `{a: {b}}`,
/// `{a: [x,y]}`, trou `[m, , n]`, `Array(n)` nu, `instanceof`.
#[test]
fn js_v6_mutations_destructure() {
    let d = dir("mut");
    let (code, out, j) = ingest(
        &d,
        "const o = Object.fromEntries([[\"a\", 1]])\n\
         console.log(o.a, Object.hasOwn(o, \"a\"), o.b)\n\
         const a = [5, 1, 4, 1]\n\
         console.log(a.lastIndexOf(1), a.splice(1, 1), a, a.unshift(9), a.shift())\n\
         a.fill(0, 1, 2)\n\
         console.log(a, [3, 1].sort(), \"x-y\".replace(\"-\", \"+\"), \"x-y\".replaceAll(\"-\", \"+\"))\n\
         console.log(Math.trunc(-4.9), Math.hypot(3, 4), Math.log2(8))\n\
         const {x = 9, c: {d = 4} = {}} = {c: {}}\n\
         console.log(x, d)\n\
         const [m, , n] = [7, 8, 9]\n\
         console.log(m, n, Array(2), [] instanceof Array, 2 instanceof Number)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1 true none\n3 [1] [5, 4, 1] 4 9\n[5, 0, 1] [1, 3] x+y x+y\n\
         -4 5 3\n9 4\n7 9 [0, 0] true false\n",
        "sortie inattendue"
    );
}
