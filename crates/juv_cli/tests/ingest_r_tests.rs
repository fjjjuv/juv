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

/// `while`/`repeat`+`break`/`next`, `else if`, `->`, `a<-b<-v`,
/// `paste0`, `seq`+`by`, `rep`, `head`/`tail`/`v[a:b]` slices,
/// `substr`, `is.*`/`as.integer`, `[[`+`[` chained, `k=v`+`...`,
/// `if`→`Lambda`, `|>` pipe gauche.
#[test]
fn r_v0_items() {
    let d = dir("items");
    let (code, out, j) = ingest(
        &d,
        &[
            "i <- 0",
            "while (i < 3) i <- i + 1",
            "cat(i, \"\\n\")",
            "repeat {",
            "    cat(\"once\\n\")",
            "    break",
            "}",
            "for (x in c(\"a\", \"b\")) {",
            "    if (x == \"a\") next",
            "    cat(x, \"\\n\")",
            "}",
            "n <- 7",
            "if (n < 5) { cat(\"lo\\n\") } else if (n < 10) { cat(\"mid\\n\") } else { cat(\"hi\\n\") }",
            "1 -> z",
            "cat(z, \"\\n\")",
            "a <- b <- 9",
            "cat(a + b, \"\\n\")",
            "cat(paste0(\"x\", 1), \"\\n\")",
            "v <- seq(1, 9, by = 2)",
            "cat(v, \"\\n\")",
            "cat(rep(c(1, 2), 3), \"\\n\")",
            "w <- 5:12",
            "cat(head(w, 2), \" \", tail(w, 2), \" \", w[3:5], \"\\n\")",
            "cat(substr(\"hello\", 2, 4), \"\\n\")",
            "cat(is.numeric(4), is.na(NULL), is.character(\"s\"), \"\\n\")",
            "cat(as.integer(\"41\") + 1, \"\\n\")",
            "m <- list(list(1, 2), list(3, 4))",
            "cat(m[[2]][1], m[[1]][[2]], \"\\n\")",
            "g <- function(x, k = 2, ...) x * k",
            "cat(g(21), \"\\n\")",
            "h <- if (TRUE) function(u) u + 1 else function(u) u",
            "cat(h(4), \"\\n\")",
            "3 |> sqrt() |> cat(\"\\n\")",
        ]
        .join("\n"),
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "while (i < 3):",
        "while true:",
        "range(1, (9 + 1), 2)",
        "([1, 2] * 3)",
        "w[0:2]",
        "w[(len(w) - 2):len(w)]",
        "w[(3 - 1):5]",
        "\"hello\"[(2 - 1):4]",
        "def g(x, k=2, *args):",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "3.0 \nonce\nb \nmid\n1 \n18.0 \nx1 \n[1, 3, 5, 7, 9] \n\
         [1, 2, 1, 2, 1, 2] \n[5, 6]   [11, 12]   [7, 8, 9] \n\
         ell \ntrue true true \n42.0 \n3 2 \n42.0 \n5.0 \n\
         1.7320508075688772\n",
        "unexpected output"
    );
}
