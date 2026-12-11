//! `fold` pass: local rules (`simplify`), constant-arm `If`s and
//! literal arithmetic folding (extracted from `rewrite.rs` —
//! ≤150 lines rule).

use crate::node::{NodeId, NodeKind};
use crate::graph::Graph;

/// Local rules on an already remapped node. May intern new
/// nodes (literals produced by folding).
pub(super) fn simplify(kind: NodeKind, g: &mut Graph) -> NodeKind {
    use NodeKind::*;
    match kind {
        // `-lit` → lit ; `not true` → false
        Unary { op: 0, operand } => match g.kind(operand) {
            Int(v) => Int(-*v),
            Float(b) => Float((-f64::from_bits(*b)).to_bits()),
            _ => Unary { op: 0, operand },
        },
        Unary { op: 1, operand } => match g.kind(operand) {
            Bool(b) => Bool(!*b),
            _ => Unary { op: 1, operand },
        },
        Binary { op, lhs, rhs } => fold_binary(g, op, lhs, rhs),
        // `x if true else y` → x — the node BECOMES the branch (interned)
        Ternary { cond, then, else_ } => match g.kind(cond) {
            Bool(true) => g.kind(then).clone(),
            Bool(false) => g.kind(else_).clone(),
            _ => Ternary { cond, then, else_ },
        },
        // `if cond: ...` — false arms removed, true absorbs the rest
        If { arms, else_ } => simplify_if(arms, else_, g),
        // `while false:` → body never executed → pass
        While { cond, body: _, else_ } if matches!(g.kind(cond), Bool(false)) => {
            if else_.is_empty() { Pass } else { Seq { body: else_ } }
        }
        // `for x in []` → nothing (possible else)
        For { iter, else_, .. } if matches!(g.kind(iter), List(xs) if xs.is_empty()) => {
            if else_.is_empty() { Pass } else { Seq { body: else_ } }
        }
        other => other,
    }
}

/// `If` with constant-condition arms:
/// `if false` → dead arm removed; first `if/elif true` absorbs the
/// rest of the chain (becomes the else_ — or the body if i==0).
pub(super) fn simplify_if(arms: Vec<NodeId>, mut else_: Vec<NodeId>, g: &mut Graph) -> NodeKind {
    use NodeKind::*;
    let mut kept = Vec::new();
    for a in &arms {
        if let Arm { cond, body } = g.kind(*a).clone() {
            match g.kind(cond) {
                Bool(false) => continue, // dead arm
                Bool(true) => {
                    // `elif true:` absorbs the end of the chain (and
                    // following arms are dead) — not pushed to kept
                    else_ = body;
                    break;
                }
                _ => {}
            }
        }
        kept.push(*a);
    }
    if kept.is_empty() {
        if else_.is_empty() { Pass } else { Seq { body: else_ } }
    } else {
        If { arms: kept, else_ }
    }
}

/// Arithmetic/comparison folding over literals.
pub(super) fn fold_binary(g: &Graph, op: u8, lhs: NodeId, rhs: NodeId) -> NodeKind {
    use NodeKind::*;
    // op : 0=+ 1=- 2=* 3=/ 4=% 5= 6=≠ 7< 8> 9≤ 10≥ 13=** 14=//
    let (lk, rk) = (g.kind(lhs), g.kind(rhs));
    if let (Int(a), Int(b)) = (lk, rk) {
        let (a, b) = (*a, *b);
        let v = match op {
            0 => a.checked_add(b).map(Int),
            1 => a.checked_sub(b).map(Int),
            2 => a.checked_mul(b).map(Int),
            3 if b != 0 => Some(Float(((a as f64) / (b as f64)).to_bits())),
            4 if b != 0 => Some(Int(a % b)),
            13 => (b as u32 <= 63 && b >= 0).then(|| a.checked_pow(b as u32)).flatten().map(Int),
            14 if b != 0 => Some(Int(a.div_euclid(b))),
            _ => None,
        };
        if let Some(k) = v {
            return k;
        }
        let c = match op {
            5 => Some(a == b),
            6 => Some(a != b),
            7 => Some(a < b),
            8 => Some(a > b),
            9 => Some(a <= b),
            10 => Some(a >= b),
            _ => None,
        };
        if let Some(c) = c {
            return Bool(c);
        }
    }
    // "a" + "b" → literal concat (small only)
    if op == 0 {
        if let (Str(a), Str(b)) = (lk, rk) {
            if a.len() + b.len() <= 256 {
                return Str(format!("{a}{b}"));
            }
        }
    }
    Binary { op, lhs, rhs }
}
