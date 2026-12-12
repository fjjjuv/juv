//! E-classes (M3): `a==b ≡ b==a`, `a<b ≡ b>a`, `-(-x) ≡ x`,
//! congruence closure — dedup via `optimize`.

use juv_gsp::egraph::EClasses;
use juv_gsp::{lower_module, optimize, Graph, NodeKind};
use juv_syntax::parse_source;

fn gsp(src: &str) -> Graph {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    g
}

/// Nb of distinct `Assign` nodes per pointed value.
fn distinct_assign_values(g: &Graph) -> usize {
    let mut vals = std::collections::HashSet::new();
    for i in 0..g.len() {
        if let NodeKind::Assign { value, .. } = g.kind(i as u32) {
            vals.insert(*value);
        }
    }
    vals.len()
}

#[test]
fn eq_commutes() {
    let g = optimize(&gsp("x = a == b\ny = b == a"));
    // les deux comparaisons fusionnent en un seul nœud Binary
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn ne_commutes() {
    let g = optimize(&gsp("x = a != b\ny = b != a"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn lt_reverses_to_gt() {
    let g = optimize(&gsp("u = a < b\nv = b > a"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn le_reverses_to_ge() {
    let g = optimize(&gsp("u = a <= b\nv = b >= a"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn double_negation() {
    let g = optimize(&gsp("w = -(-x)\nv = x"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn congruence_climbs() {
    // internal equality makes the enclosing contexts merge
    let g = optimize(&gsp("x = f(a == b)\ny = f(b == a)"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn concat_not_commutative() {
    // `s + t` et `t + s` NE fusionnent PAS (strings non commutatives)
    let g = optimize(&gsp("x = s + t\ny = t + s"));
    assert_eq!(distinct_assign_values(&g), 2);
}

#[test]
fn impure_operands_not_commuted() {
    // `f() == g()` vs `g() == f()` — side effects → no symmetry
    let g = optimize(&gsp(
        "def f(): return 1\ndef g(): return 2\nx = f() == g()\ny = g() == f()",
    ));
    assert_eq!(distinct_assign_values(&g), 2);
}

#[test]
fn saturate_counts_classes() {
    let g = gsp("x = a == b\ny = b == a\nz = a < b\nw = b > a");
    let mut ec = EClasses::saturate(&g);
    // 4 exprs → 2 expression classes
    assert!(ec.n_classes() < g.len());
}

/// D6 — `-(-(-…-x))` chain of 500 negations: the signature
/// recursion must stop at MAX_SIG_DEPTH without overflowing.
#[test]
fn deep_negation_chain_no_stack_overflow() {
    let mut g = Graph::new();
    let mut cur = g.intern(NodeKind::Ident("x".into()), 1);
    for _ in 0..500 {
        cur = g.intern(NodeKind::Unary { op: 0, operand: cur }, 1);
    }
    g.root = Some(cur);
    let mut ec = EClasses::saturate(&g);
    let out = ec.rebuild(&g);
    // finite, coherent output — reaching this point = no overflow
    assert!(out.len() <= g.len());
}

#[test]
fn mul_commutes() {
    // `a * b ≡ b * a` (purs : `*` est commutatif en Juv —
    // str/list × num give same result or same error).
    let g = optimize(&gsp("x = a * b\ny = b * a"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn zero_sub_is_neg() {
    // `0 - x ≡ -x`: symmetric errors on every type.
    let g = optimize(&gsp("u = -x\nv = 0 - x"));
    assert_eq!(distinct_assign_values(&g), 1);
    // `0.0 - x` NOT equivalent: would yield a float != `-x` (Int).
    let g = optimize(&gsp("u = -x\nv = 0.0 - x"));
    assert_eq!(distinct_assign_values(&g), 2);
}

#[test]
fn impure_mul_not_commuted() {
    // `f() * g()` — side effects → no symmetry.
    let g = optimize(&gsp(
        "def f(): return 1\ndef g(): return 2\nx = f() * g()\ny = g() * f()",
    ));
    assert_eq!(distinct_assign_values(&g), 2);
}

/// I-2 — "exploration" equivalences: `not(cmp)`, `a+(-b)`,
/// `Ternary` with negated condition — all safe without purity (same
/// evaluation order in both forms).
#[test]
fn not_cmp_inverts() {
    for (a, b) in [
        ("u = not (a < b)", "v = a >= b"),
        ("u = not (a == b)", "v = a != b"),
        ("u = not (a <= b)", "v = a > b"),
    ] {
        let g = optimize(&gsp(&format!("{a}
{b}")));
        assert_eq!(distinct_assign_values(&g), 1, "{a} ≡ {b}");
    }
}

#[test]
fn not_cmp_inverts_impure() {
    // `not f() < g()` — safe even if impure: `not` evaluates nothing.
    let g = optimize(&gsp(
        "def f(): return 1
def g(): return 2
u = not (f() < g())
v = f() >= g()",
    ));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn add_neg_is_sub() {
    let g = optimize(&gsp("u = a - b
v = a + (-b)"));
    assert_eq!(distinct_assign_values(&g), 1);
}

#[test]
fn ternary_negated_cond() {
    let g = optimize(&gsp("p = x if not c else y
q = y if c else x"));
    assert_eq!(distinct_assign_values(&g), 1);
}
