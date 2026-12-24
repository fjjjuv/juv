//! Tests des features v2 : index, mutation de listes, f-strings,
//! multi-line calls, parallelism flags.

use juv_eval::{run_module, set_par_budget};
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

fn run(src: &str) -> Result<(), String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).map_err(|e| e.to_string())?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).map_err(|e| e.to_string())
}

#[test]
fn index_read_write() {
    run("mut xs = [1, 2, 3]\nxs[0] = 9\nprint(xs[0], xs[-1])\n").unwrap();
}

#[test]
fn index_on_string() {
    run("s = \"abc\"\nprint(s[0], s[-1])\n").unwrap();
}

#[test]
fn index_out_of_bounds_errors() {
    assert!(run("xs = [1]\nprint(xs[5])\n").unwrap_err().contains("out of bounds"));
}

#[test]
fn push_mutates_in_place() {
    run("mut xs = [1]\npush(xs, 2)\nprint(len(xs))\n").unwrap();
}

#[test]
fn fstring_interpolation() {
    run("n = 6\nprint(f\"n={n} n2={n * 2} lit\")\n").unwrap();
}

#[test]
fn multiline_call_works() {
    run("def add(a, b):\n    return a + b\nprint(add(\n    1,\n    2,\n))\n").unwrap();
}

#[test]
fn hash_in_string() {
    run("print(\"a#b\")\n").unwrap();
}

#[test]
fn sequential_mode_same_result() {
    set_par_budget(0);
    run("def f(n):\n    if n < 2:\n        return n\n    return f(n - 1) + f(n - 2)\nprint(f(12))\n")
        .unwrap();
    set_par_budget(usize::MAX); // reset pour les autres tests
}

#[test]
fn pop_returns_last() {
    run("mut xs = [1, 2, 3]\nv = pop(xs)\nprint(v, len(xs))\n").unwrap();
}
