//! Canonical signatures (I-2 — equivalence "exploration"):
//! `not(cmp)`, `a+(-b)`, `Ternary` with negated cond normalization
//! + commutativities/reversals — extracted from `egraph.rs`.

use crate::children::map_children;
use crate::egraph::EClasses;
use crate::escore::pure;
use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

impl EClasses {
    /// Canonical signature: children → representatives, normalized
    /// for symmetric operators. Same signature ⇒ same value.
    pub(super) fn signature(&mut self, g: &Graph, i: NodeId) -> NodeKind {
        self.sig_depth(g, i, crate::egraph::MAX_SIG_DEPTH)
    }

    /// `depth` bounds the `-(-x)` recursion (D6 — adversarial chains).
    pub(super) fn sig_depth(&mut self, g: &Graph, i: NodeId, depth: u32) -> NodeKind {
        let kind = map_children(g.kind(i), &mut |c| self.find(c));
        use NodeKind::*;
        match kind {
            // `==`/`≠` symmetric → sorted children (pure only —
            // swapping the eval order of f() == g() would be observable).
            Binary { op, lhs, rhs }
                if matches!(op, 5 | 6)
                    && pure(g, lhs)
                    && pure(g, rhs)
                    && lhs > rhs =>
            {
                Binary { op, lhs: rhs, rhs: lhs }
            }
            // Reversal: `a < b ≡ b > a`, `a <= b ≡ b >= a`.
            Binary { op: 7, lhs, rhs } if pure(g, lhs) && pure(g, rhs) => {
                Binary { op: 8, lhs: rhs, rhs: lhs }
            }
            Binary { op: 9, lhs, rhs } if pure(g, lhs) && pure(g, rhs) => {
                Binary { op: 10, lhs: rhs, rhs: lhs }
            }
            // `a * b ≡ b * a` (pure): `*` is commutative in Juv —
            // str/list × num give the same result or the same
            // error in both orders (`+` does not: "a"+"b").
            Binary { op: 2, lhs, rhs }
                if pure(g, lhs) && pure(g, rhs) && lhs > rhs =>
            {
                Binary { op: 2, lhs: rhs, rhs: lhs }
            }
            // `0 - x ≡ -x`: symmetric errors on every type
            // (`0 - "s"` and `-"s"` both fail; i64::MIN too).
            // `Int(0)` only: `0.0 - x` would yield a float ≠ `-x`.
            Binary { op: 1, lhs, rhs } if matches!(g.kind(lhs), Int(0)) => {
                Unary { op: 0, operand: rhs }
            }
            // `-(-x) ≡ x` — double negation cancels (same domain):
            // the signature of `-(-x)` is that of `x` directly.
            Unary { op: 0, operand } => {
                if depth > 0 {
                    if let Unary { op: 0, operand: y } =
                        g.kind(self.find(operand))
                    {
                        let y = self.find(*y);
                        return self.sig_depth(g, y, depth - 1);
                    }
                }
                Unary { op: 0, operand }
            }
            // `not (a cmp b) ≡ a cmp' b` — `not` evaluates nothing
            // more and the comparison has the same domain: safe
            // WITHOUT a purity condition (I-2 exploration).
            Unary { op: 1, operand } => {
                if let Binary { op, lhs, rhs } =
                    g.kind(self.find(operand))
                {
                    let inv = match op {
                        5 => Some(6),
                        6 => Some(5),
                        7 => Some(10),
                        8 => Some(9),
                        9 => Some(8),
                        10 => Some(7),
                        _ => None,
                    };
                    if let Some(op) = inv {
                        return Binary { op, lhs: *lhs, rhs: *rhs };
                    }
                }
                Unary { op: 1, operand }
            }
            // `a + (-b) ≡ a - b` — same evaluations in the same
            // order (`a`, `b`, then the op): safe for every type.
            Binary { op: 0, lhs, rhs } => {
                if let Unary { op: 0, operand } = g.kind(self.find(rhs)) {
                    Binary { op: 1, lhs, rhs: *operand }
                } else {
                    Binary { op: 0, lhs, rhs }
                }
            }
            // `x if not c else y ≡ y if c else x` — `c` evaluated
            // once in both forms, branches swapped.
            Ternary { cond, then, else_ } => {
                if let Unary { op: 1, operand } = g.kind(self.find(cond)) {
                    Ternary { cond: *operand, then: else_, else_: then }
                } else {
                    Ternary { cond, then, else_ }
                }
            }
            k => k,
        }
    }
}
