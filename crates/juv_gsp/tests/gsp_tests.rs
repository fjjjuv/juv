//! Tests du GSP : hash-consing / déduplication.

use juv_gsp::{lower_module, Graph, NodeKind};
use juv_syntax::parse_source;

fn gsp(src: &str) -> Graph {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    g
}

#[test]
fn dedup_identical_subexprs() {
    // `n - 1` apparaît 3 fois → interné une seule fois
    let g = gsp("a = n - 1\nb = n - 1\nc = n - 1\n");
    let subs = (0..g.len())
        .filter(|&i| matches!(g.kind(i as u32), NodeKind::Binary { .. }))
        .count();
    assert_eq!(subs, 1);
}

#[test]
fn dedup_repeated_stmts() {
    let g = gsp("print(1)\nprint(1)\nprint(1)\n");
    // un seul nœud Call + un seul ExprStmt
    let calls = (0..g.len())
        .filter(|&i| matches!(g.kind(i as u32), NodeKind::Call { .. }))
        .count();
    assert_eq!(calls, 1);
}

#[test]
fn dedup_ratio_grows() {
    let g = gsp("x = f(1)\ny = f(1)\nz = f(1)\n");
    assert!(g.dedup_ratio(10) > 1.0);
}

#[test]
fn distinct_exprs_distinct_nodes() {
    let g = gsp("a = 1 + 2\nb = 1 + 3\n");
    let bins = (0..g.len())
        .filter(|&i| matches!(g.kind(i as u32), NodeKind::Binary { .. }))
        .count();
    assert_eq!(bins, 2);
}

#[test]
fn fib_graph_is_compact() {
    let src = "def fib(n):\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\nprint(fib(10))\n";
    let g = gsp(src);
    assert!(g.len() < 30, "graphe trop gros: {}", g.len());
}

#[test]
fn dump_mentions_nodes() {
    let g = gsp("x = 1\n");
    let d = g.dump();
    assert!(d.contains("Int"));
}
