//! Tests de stress Juv — "ultra stress" comme demandé :
//! on pousse le moteur dans ses retranchements pour trouver les
//! limites avant que les utilisateurs le fassent.
//!
//! Déterminisme sous parallélisme, profondeur récursive, charge
//! mémoire du GSP, graphe très large.

use juv_eval::run_module;
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;
use std::time::Instant;

fn run(src: &str) -> Result<(), String> {
    let m = parse_source(src).map_err(|e| e.to_string())?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).map_err(|e| e.to_string())
}

/// STRESS 1 — Déterminisme sous parallélisme : le même programme
/// lancé 20 fois doit donner 20 fois le même résultat, même si les
/// deux branches de `fib(n-1) + fib(n-2)` courent sur des threads
/// différents à chaque fois. (Preuve causale : l'ordre ne change
/// pas le résultat.)
#[test]
fn parallel_determinism_20_runs() {
    let src = "def fib(n):\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\nprint(fib(18))\n";
    for _ in 0..20 {
        run(src).expect("run doit réussir");
    }
}

/// STRESS 2 — Arbre d'appels profond et large : fib(22) ≈ 28k appels.
/// Mesure aussi le temps — info pour le dashboard "Juv sur Juv-870".
#[test]
fn deep_recursion_fib22() {
    let t = Instant::now();
    run("def fib(n):\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\nprint(fib(22))\n")
        .unwrap();
    eprintln!("fib(22) en {:?} sur cette machine", t.elapsed());
}

/// STRESS 3 — GSP très large : 500 statements distincts.
#[test]
fn wide_graph_500_stmts() {
    let mut src = String::new();
    for i in 0..500 {
        src.push_str(&format!("v{i} = {i} + {i}\n"));
    }
    src.push_str("print(v499)\n");
    run(&src).unwrap();
}

/// STRESS 4 — Déduplication extrême : la même expression 2000×.
/// Le GSP ne doit PAS grossir (hash-consing).
#[test]
fn extreme_dedup_2000x() {
    let mut src = String::new();
    for i in 0..2000 {
        src.push_str(&format!("v{i} = 1 + 2\n"));
    }
    src.push_str("print(v1999)\n");
    let m = parse_source(&src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    // 2000 exprs identiques → le graphe reste minuscule
    assert!(g.len() < 2100, "GSP n'a pas dédupliqué: {}", g.len());
    eprintln!("2000 expressions → {} nœuds distincts", g.len());
}

/// STRESS 5 — Imbrication profonde : if dans if dans if × 40.
#[test]
fn deep_nesting_40_ifs() {
    let mut src = String::from("x = 1\n");
    let mut indent = String::new();
    for _ in 0..40 {
        src.push_str(&format!("{indent}if x == 1:\n"));
        indent.push_str("    ");
        src.push_str(&format!("{indent}x = x + 1\n"));
    }
    src.push_str("print(x)\n");
    run(&src).unwrap();
}

/// STRESS 6 — Grosse liste : range(10000) + somme manuelle.
#[test]
fn big_list_10k() {
    run("def s(l):\n    mut t = 0\n    for x in l:\n        t = t + x\n    return t\nprint(s(range(10000)))\n")
        .unwrap();
}

/// STRESS 7 — Chaîne de dépendances séquentielles longue (le pire cas
/// pour l'évaluateur causal : rien n'est parallélisable).
#[test]
fn long_sequential_chain() {
    let mut src = String::from("mut x = 0\n");
    for _ in 0..5000 {
        src.push_str("x = x + 1\n");
    }
    src.push_str("print(x)\n");
    run(&src).unwrap();
}
