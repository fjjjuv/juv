//! X1-Julia v0 (T3) — lexer `#`, `=:`/`=>`/`<:`/`::`/`...`,
//! Pratt `a:s:b`/`a:b`→`range` (bornes incluses), `? :`→IfExp,
//! `&&`/`||`, `.op`→broadcast (`n_add`/`n_mul`/lambda-map),
//! `function`/`f(x)=e`, `if/elseif`, `while`, `for i in 1:n`
//! (+ tuple), `let`, `try/catch/finally`, `struct`→class+init,
//! `Dict(k=>v)`, `lget`/`jget`/`lset`/`jset` 1-base, `isa`,
//! comprehension `[e for x in it]`, `enumerate` 1-based.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjl_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.jl` → contents of `t.juv` (or stderr on failure).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.jl");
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

/// Functions (`function` + short), `for i in 1:n` (inclusive),
/// `global x +=`, `push!`, `lget`/`lset`, `Dict`, `uppercase`,
/// ternary, `parse(Int,…)`, `println` multi-args without sep.
#[test]
fn julia_v0_core() {
    let d = dir("core");
    let (code, out, j) = ingest(
        &d,
        &[
            "function fib(n)",
            "    if n < 2",
            "        return n",
            "    end",
            "    return fib(n - 1) + fib(n - 2)",
            "end",
            "println(\"fib(20) = \", fib(20))",
            "x = 0",
            "for i in 1:10",
            "    global x += i",
            "end",
            "println(\"sum = \", x)",
            "v = [1, 2, 3]",
            "push!(v, 4)",
            "println(v[1], \" \", v[end], \" \", length(v))",
            "d = Dict(\"a\" => 1, \"b\" => 2)",
            "d[\"c\"] = 3",
            "println(d[\"a\"], \" \", d[\"c\"], \" \", haskey(d, \"b\"))",
            "y = x > 40 ? \"big\" : \"small\"",
            "println(y)",
            "println(parse(Int, \"42\") + 1)",
        ]
        .join("\n"),
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "def fib(n):",
        "for i in range(1, (10 + 1)):",
        "push(v, 4)",
        "lget(v, 1)",
        "{\"a\": 1, \"b\": 2}",
        "lset(d, \"c\", 3)",
        "(\"big\" if (x > 40) else \"small\")",
        "int(\"42\")",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "fib(20) = 6765\nsum = 55\n1 4 4\n1 3 true\nbig\n43\n",
        "unexpected output"
    );
}

/// `struct`→class+init (`p.x`→jget/jset), `while`+`global`,
/// `let`, `try`/`catch`/`finally`, tuple-`for`, comprehension,
/// `elseif`, `isa`, broadcast `.+`, `&&`, `enumerate` 1-base.
#[test]
fn julia_v0_items() {
    let d = dir("items");
    let (code, out, j) = ingest(
        &d,
        &[
            "square(x) = x^2",
            "println(square(9))",
            "mutable struct Point",
            "    x",
            "    y::Float64",
            "end",
            "p = Point(3, 4)",
            "println(p.x + p.y)",
            "p.x = 10",
            "i = 0",
            "while i < 3",
            "    global i += 1",
            "end",
            "println(i)",
            "let q = 5",
            "    println(q * 2)",
            "end",
            "try",
            "    error(\"boom\")",
            "catch e",
            "    println(\"caught\")",
            "finally",
            "    println(\"fin\")",
            "end",
            "for (a, b) in [(1, 2), (3, 4)]",
            "    println(a + b)",
            "end",
            "v = [x^2 for x in 1:4]",
            "println(v)",
            "n = 7",
            "if n < 5",
            "    println(\"lo\")",
            "elseif n < 10",
            "    println(\"mid\")",
            "end",
            "println(n isa Int, \" \", 3.5 isa Float64)",
            "ok = n > 5 && n < 10",
            "println(ok)",
            "for (i, x) in enumerate([\"a\", \"b\"])",
            "    println(i, \":\", x)",
            "end",
        ]
        .join("\n"),
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "class Point:",
        "def init(self, x, y):",
        "jget(p, \"x\")",
        "jset(p, \"x\", 10)",
        "[(x ** 2) for x in range(1, (4 + 1))]",
        "zip(range(1, (len(",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "81\n7\n3\n10\ncaught\nfin\n3\n7\n[1, 4, 9, 16]\nmid\n\
         true true\ntrue\n1:a\n2:b\n",
        "unexpected output"
    );
}
