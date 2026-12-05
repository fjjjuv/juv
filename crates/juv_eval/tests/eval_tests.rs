//! Tests d'évaluation : on exécute et on capture via une fonction
//! `check` : on réutilise `print` ? Non — on évalue et on inspecte
//! l'env via un programme qui lève en cas d'échec.
//!
//! Stratégie : `assert_eq`-like via `fail` builtin ? Plus simple :
//! on teste via des programmes qui terminent sans erreur, et les
//! erreurs attendues sont vérifiées par EvalError.

use juv_eval::run_module;
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

/// Exécute un source Juv, retourne Ok/Err.
fn run(src: &str) -> Result<(), String> {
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
    let e = run("print(inconnu)\n").unwrap_err();
    assert!(e.contains("inconnu"));
}

#[test]
fn division_by_zero_errors() {
    assert!(run("x = 1 / 0\n").unwrap_err().contains("zéro"));
}

#[test]
fn wrong_arg_count_errors() {
    let e = run("def f(a): return a\nf(1, 2)\n").unwrap_err();
    // Format M1.9 : intervalle requis..max (défauts possibles)
    assert!(e.contains("attend 1..1 args"));
}

#[test]
fn type_error_on_add_int_str() {
    assert!(run("x = 1 + \"a\"\n").unwrap_err().contains("invalide"));
}

#[test]
fn builtins_work() {
    run("print(len([1,2,3]), abs(-2), str(9), int(4.7), type(1))\n").unwrap();
}
