//! X1-Rust v0 — lexer (`//`, `/* */` imbriqués, lifetimes `'a`,
//! raw `r#".."#`, char, suffixes numériques), Pratt (`&&`/`||`/
//! `as`/`..`/`..=`), `let`+déstructuration tuple, `if`/`while`/
//! `loop`/`for pat in`, `match` stmt→If / expr→IfExp, `struct`→
//! class + `impl`→méthodes, `enum` unit→consts `N_V`, closures→
//! Lambda, macros `println!`/`format!`/`assert!`/`panic!`/`vec!`,
//! méthodes→builtins `r*` (`.push`/`.insert`/`.unwrap`/`.len`).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingr_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.rs` → contenu de `t.juv` (ou stderr si échec).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.rs");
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

/// Fonctions + retour implicite, `struct`+`impl`→classe (`self`,
/// `P::new`), `match` expr, `HashMap`, `for i in 0..=3`, `println!`
/// `format!`, déstructuration tuple, `as` cast.
#[test]
fn rust_v0_procedural() {
    let d = dir("proc");
    let (code, out, j) = ingest(
        &d,
        "struct P { x: i64, y: i64 }\n\
         impl P {\n\
             fn new(a: i64, b: i64) -> P { P { x: a, y: b } }\n\
             fn sum(&self) -> i64 { self.x + self.y }\n\
         }\n\
         fn fib(n: i64) -> i64 {\n\
             if n < 2 { return n; }\n\
             fib(n - 1) + fib(n - 2)\n\
         }\n\
         fn dbl(x: i64) -> i64 { x * 2 }\n\
         fn main() {\n\
             let p = P::new(10, 20);\n\
             println!(\"fib={} sum={}\", fib(10), p.sum());\n\
             let mut m = std::collections::HashMap::new();\n\
             m.insert(\"a\", 1);\n\
             println!(\"a={}\", m[\"a\"]);\n\
             let sm = p.sum();\n\
             let s = match sm { 30 => 30, _ => 0 };\n\
             println!(\"m={}\", s);\n\
             for i in 0..=3 { println!(\"i{}\", i); }\n\
             let (a, b) = (1, 2);\n\
             println!(\"t={} d={}\", a + b, dbl(4));\n\
             let c = 'A' as u8;\n\
             let f = format!(\"c={}\", c);\n\
             println!(\"{}\", f);\n\
         }\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "class P:",
        "def new(a, b):",
        "def sum(self):",
        "return (fib((n - 1)) + fib((n - 2)))",
        "return (x * 2)",
        "rinsert(m, \"a\", 1)",
        "for i in range(0, (3 + 1)):",
        "_d0 = [1, 2]",
        "main()",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "fib=55 sum=30\na=1\nm=30\ni0\ni1\ni2\ni3\nt=3 d=8\nc=A\n",
        "sortie inattendue"
    );
}

/// `Option` (`Some`/`unwrap`/`unwrap_or`/`is_none`), `vec!`/`push`/
/// `len`, `.iter().enumerate()`, `map`/`filter`/`collect`, `enum` à
/// discriminants explicites, `assert!`, `while`/`loop`, `panic!`
/// en fin de programme, chaîne brute `r#".."#`.
#[test]
fn rust_v0_methods() {
    let d = dir("meth");
    let (code, out, j) = ingest(
        &d,
        "enum Dir { East = 1, South = 6 }\n\
         fn main() {\n\
             let mut v = vec![1, 2, 3];\n\
             v.push(4);\n\
             println!(\"len={}\", v.len());\n\
             for (i, x) in v.iter().enumerate() { println!(\"e {}:{}\", i, x); }\n\
             let o: Option<i64> = Some(5);\n\
             println!(\"o={} d={}\", o.unwrap(), o.unwrap_or(9));\n\
             let n: Option<i64> = None;\n\
             println!(\"none={}\", n.is_none());\n\
             let sq: Vec<i64> = v.iter().map(|x| x * x).collect();\n\
             println!(\"sq={}\", sq.len());\n\
             let big: Vec<i64> = v.iter().filter(|x| *x > 2).collect();\n\
             println!(\"big={}\", big.len());\n\
             println!(\"dir={} {}\", Dir::East, Dir::South);\n\
             let r = r#\"lit \"ok\"\"#;\n\
             println!(\"{}\", r);\n\
             assert!(v.len() == 4);\n\
             let mut k = 0;\n\
             while k < 2 { println!(\"w{}\", k); k += 1; }\n\
             loop { println!(\"once\"); break; }\n\
             println!(\"fin\");\n\
         }\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "Dir_East = 1",
        "Dir_South = 6",
        "push(v, 4)",
        "runwrap(o)",
        "(o != none)",
        "enumerate(v)",
        "map(",
        "filter(",
        "rassert(",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "len=4\ne 0:1\ne 1:2\ne 2:3\ne 3:4\no=5 d=5\nnone=true\nsq=4\n\
         big=2\ndir=1 6\nlit \"ok\"\nw0\nw1\nonce\nfin\n",
        "sortie inattendue"
    );
}
