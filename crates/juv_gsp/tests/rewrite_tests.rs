//! Réécriture du GSP (M3-v0) : pliage constant, code mort.

use juv_gsp::{lower_module, optimize, Graph, NodeKind};
use juv_syntax::parse_source;

fn gsp(src: &str) -> Graph {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    g
}

/// Trouve un nœud de kind donné (matcher simple).
fn has(g: &Graph, f: impl Fn(&NodeKind) -> bool) -> bool {
    (0..g.len()).any(|i| f(g.kind(i as u32)))
}

#[test]
fn folds_arithmetic() {
    let g = optimize(&gsp("x = 2 + 3 * 4"));
    assert!(has(&g, |k| matches!(k, NodeKind::Int(14))));
    assert!(!has(&g, |k| matches!(k, NodeKind::Binary { .. })));
}

#[test]
fn folds_comparison() {
    let g = optimize(&gsp("x = 5 > 3"));
    assert!(has(&g, |k| matches!(k, NodeKind::Bool(true))));
}

#[test]
fn folds_str_concat_small() {
    let g = optimize(&gsp("x = \"a\" + \"b\""));
    assert!(has(&g, |k| matches!(k, NodeKind::Str(s) if s == "ab")));
}

#[test]
fn negates_literal() {
    let g = optimize(&gsp("x = -5"));
    assert!(has(&g, |k| matches!(k, NodeKind::Int(-5))));
}

#[test]
fn if_true_becomes_body() {
    let g = optimize(&gsp("if true:\n    print(1)"));
    assert!(!has(&g, |k| matches!(k, NodeKind::If { .. })));
    assert!(has(&g, |k| matches!(k, NodeKind::Seq { .. } | NodeKind::Pass)));
}

#[test]
fn if_false_removed_else_kept() {
    let g = optimize(&gsp("if false:\n    print(1)\nelse:\n    print(2)"));
    assert!(!has(&g, |k| matches!(k, NodeKind::If { .. })));
}

#[test]
fn while_false_is_pass() {
    let g = optimize(&gsp("while false:\n    print(1)"));
    assert!(has(&g, |k| matches!(k, NodeKind::Pass)));
    assert!(!has(&g, |k| matches!(k, NodeKind::While { .. })));
}

#[test]
fn for_over_empty_list_is_pass() {
    let g = optimize(&gsp("for x in []:\n    print(x)"));
    assert!(has(&g, |k| matches!(k, NodeKind::Pass)));
}

#[test]
fn ternary_const_cond() {
    let g = optimize(&gsp("x = 1 if true else 2"));
    assert!(has(&g, |k| matches!(k, NodeKind::Int(1))));
    assert!(!has(&g, |k| matches!(k, NodeKind::Ternary { .. })));
}

#[test]
fn dynamic_exprs_untouched() {
    // PAS de règle `x + 0 → x` (Juv est dynamiquement typé)
    let g = optimize(&gsp("x = n + 0"));
    assert!(has(&g, |k| matches!(k, NodeKind::Binary { .. })));
    let g = optimize(&gsp("if x:\n    y = 1"));
    assert!(has(&g, |k| matches!(k, NodeKind::If { .. })));
}

#[test]
fn elif_true_becomes_else() {
    // `if x: A elif true: B else: C` → `if x: A else: B`
    let g = optimize(&gsp("if x:\n    a = 1\nelif true:\n    a = 2\nelse:\n    a = 3"));
    for i in 0..g.len() {
        if let NodeKind::If { arms, else_ } = g.kind(i as u32) {
            assert_eq!(arms.len(), 1);
            assert!(!else_.is_empty());
            return;
        }
    }
    panic!("If attendu");
}

#[test]
fn no_div_by_zero_fold() {
    // `5/0` : pas de pliage (l'erreur runtime doit survivre)
    let g = optimize(&gsp("x = 5 / 0"));
    assert!(has(&g, |k| matches!(k, NodeKind::Binary { .. })));
}

#[test]
fn optimize_is_idempotent() {
    let g = gsp("x = 1 + 2\nif true:\n    y = 3");
    let once = optimize(&g);
    let twice = optimize(&once);
    assert_eq!(once.len(), twice.len());
}
