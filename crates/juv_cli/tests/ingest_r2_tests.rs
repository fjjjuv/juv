//! X1-R v0 (suite) — `while`/`repeat`/`else if`/opérateurs
//! chaînés — split from `ingest_r_tests.rs` (150-line cap) ;
//! helpers dupliqués (crate de test séparé).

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
