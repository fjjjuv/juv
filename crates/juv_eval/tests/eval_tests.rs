//! Evaluation tests: we run and capture via a `check`
//! function: reuse `print`? No — we evaluate and inspect
//! the env via a program that raises on failure.
//!
//! Strategy: `assert_eq`-like via `fail` builtin? Simpler:
//! test via programs that finish without error, and the
//! expected errors are checked via EvalError.

use juv_eval::run_module;
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

/// Runs a Juv source, returns Ok/Err.
fn run(src: &str) -> Result<(), String> {
    // Messages are i18n'd (`juv lang fr`) — pin English so the
    // assertions below don't depend on the user's config.
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).map_err(|e| e.to_string())?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).map_err(|e| e.to_string())
}

#[test]
fn arithmetic_and_assign() {
    run("x = 1 + 2 * 3\ny = x - 10\nprint(y)\n").unwrap();
}

#[test]
fn function_call_and_return() {
    run("def add(a, b):\n    return a + b\nprint(add(2, 3))\n").unwrap();
}

#[test]
fn recursion_fib() {
    run("def f(n):\n    if n < 2:\n        return n\n    return f(n - 1) + f(n - 2)\nprint(f(10))\n")
        .unwrap();
}

#[test]
fn while_loop_with_mut() {
    run("mut i = 0\nwhile i < 5:\n    i = i + 1\nprint(i)\n").unwrap();
}

/// env::assign regression: `m = v` in a block nested ≥2 levels
/// (`if` in `for`, `while` in `if`…) must reach the variable
/// deep — the old code only tested the immediate parent and
/// swallowed the assignment into a local shadow lost at block end.
#[test]
fn assign_through_nested_scopes() {
    run("def smax(xs):\n    mut m = xs[0]\n    for x in xs:\n        if x > m:\n            m = x\n    return m\nassert smax([3, 9, 1, 7]) == 9\n").unwrap();
    run("mut m = 0\nfor x in [1, 5]:\n    if x > 2:\n        m = 99\nassert m == 99\n").unwrap();
    run("def outer():\n    mut n = 0\n    if true:\n        while n < 3:\n            n = n + 1\n    return n\nassert outer() == 3\n").unwrap();
    run("mut t = 0\nfor i in range(4):\n    if i > 1:\n        if i > 2:\n            t = t + 10\n        else:\n            t = t + 1\nassert t == 11\n").unwrap();
}

#[test]
fn for_over_range_and_list() {
    run("for i in range(3):\n    print(i)\nfor x in [1, 2]:\n    print(x)\n")
        .unwrap();
}

#[test]
fn if_elif_else() {
    run("x = 5\nif x > 10:\n    print(1)\nelif x == 5:\n    print(2)\nelse:\n    print(3)\n")
        .unwrap();
}

#[test]
fn seq_block_runs() {
    run("seq:\n    print(1)\n    print(2)\n").unwrap();
}

#[test]
fn unknown_name_errors() {
    let e = run("print(zzz_unknown)\n").unwrap_err();
    assert!(e.contains("unknown"));
}

#[test]
fn division_by_zero_errors() {
    assert!(run("x = 1 / 0\n").unwrap_err().contains("zero"));
}

#[test]
fn wrong_arg_count_errors() {
    let e = run("def f(a): return a\nf(1, 2)\n").unwrap_err();
    // M1.9 format: required..max interval (defaults possible)
    assert!(e.contains("expects 1..1 args"));
}

#[test]
fn type_error_on_add_int_str() {
    assert!(run("x = 1 + \"a\"\n").unwrap_err().contains("invalid"));
}

#[test]
fn builtins_work() {
    run("print(len([1,2,3]), abs(-2), str(9), int(4.7), type(1))\n").unwrap();
}


#[test]
fn n7_n17_n19_num_builtins() {
    // N7 — round(x, n) 2-arg Python.
    run("print(round(3.14159, 2))\nprint(round(1234.5, -2))\n").unwrap();
    // N17 — wrapping i64 : PRNG/LCG/checksums.
    run("s = wadd(wmul(1, 6364136223846793005), 1442695040888963407)\nprint(s)\nprint(wmul(9223372036854775807, 2))\n").unwrap();
    // N19 — isinstance builtins + liste de types + classes.
    run("print(isinstance(1, int), isinstance('a', str), isinstance(1, [int, str]))\nclass A:\n    pass\nprint(isinstance(A(), A), isinstance(A(), int))\n").unwrap();
    // Erreurs propres.
    assert!(run("print(round(1, 2, 3))\n").is_err());
    assert!(run("print(isinstance(1, print))\n").is_err());
    assert!(run("print(wadd(1))\n").is_err());
}
