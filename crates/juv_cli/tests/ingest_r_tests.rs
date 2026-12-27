//! X1-R v0 (T3) — `#` lexer, dotted idents `a.b`, `%x%`,
//! `<-`/`<<-`/`=`/`->`/`->>` chained, backticks; Pratt `a:b`→
//! `range` (incluses), `^` droite, `|>` pipe ; `function`→Fn
//! (tailify — implicit R return) + `...`→`*args` + `k=v` defs;
//! `if`/`else if`, `while`, `for x in v`, `repeat`→`while true`,
//! `break`/`next` ; `c(...)`→List/Dict, `v[i]`/`v[[i]]`→`lget`
//! 1-based, `v[a:b]`→Slice, `x$a`→`jget`, `pkg::f` erased;
//! routages `cat`/`paste`/`substr`/`head`/`tail`/`ncol`/`mean`/
//! `names`/`unlist`/`seq*`/`rep`/`sort`/`is.*`/`as.*`/`sapply`.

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

/// `ingest t.R` → contents of `t.juv` (or stderr on failure).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.R");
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

/// `function`+tailify, `for i in 1:n` (incluses), `lget`/`lset`,
/// `c()`→List, `c(k=v)`→Dict, `paste`, ternary `if` expr,
/// `sapply` (reversed args→`map`), left assoc `-`/`/`.
/// B19 : `+`/`-`/`*`/`/`/`^` → `n_*` broadcast (sémantique
/// vectorielle R) — résultats Float (contrat `n_*`), d'où les
/// `.0` dans la sortie.
#[test]
fn r_v0_core() {
    let d = dir("core");
    let (code, out, j) = ingest(
        &d,
        &[
            "fib <- function(n) {",
            "    if (n < 2) return(n)",
            "    fib(n - 1) + fib(n - 2)",
            "}",
            "cat(\"fib(20) =\", fib(20), \"\\n\")",
            "x <- 0",
            "for (i in 1:10) {",
            "    x <- x + i",
            "}",
            "cat(\"sum =\", x, \"\\n\")",
            "v <- c(1, 2, 3)",
            "v[4] <- 4",
            "cat(v[1], \" \", v[length(v)], \" \", length(v), \"\\n\")",
            "d <- c(a = 1, b = 2)",
            "d$c <- 3",
            "cat(d$a, \" \", d$c, \" \", \"b\" %in% names(d), \"\\n\")",
            "s <- paste(\"a\", \"b\", \"c\")",
            "cat(s, \" \", nchar(s), \"\\n\")",
            "y <- if (x > 40) \"big\" else \"small\"",
            "cat(y, \"\\n\")",
            "sq <- sapply(1:5, function(t) t * t)",
            "cat(sq, \"\\n\")",
            "cat(10 - 3 - 2, \" \", 10 / 2 / 5, \"\\n\")",
        ]
        .join("\n"),
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "def fib(n):",
        "for i in range(1, (10 + 1)):",
        "lset(v, 4, 4)",
        "lget(v, 1)",
        "{\"a\": 1, \"b\": 2}",
        "jset(d, \"c\", 3)",
        "(\"big\" if (x > 40) else \"small\")",
        "map((lambda t: n_mul(t, t)), range(1, (5 + 1)))",
        "n_sub(n_sub(10, 3), 2)",
        "n_div(n_div(10, 2), 5)",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "fib(20) = 6765.0 \nsum = 55.0 \n1   4   4 \n1   3   true \n\
         a b c   5 \nbig \n[1.0, 4.0, 9.0, 16.0, 25.0] \n5.0   1.0 \n",
        "unexpected output"
    );
}
