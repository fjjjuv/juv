//! Signatures canoniques (I-2 — « exploration » des équivalences)
//! : normalisation `not(cmp)`, `a+(-b)`, `Ternary` à cond niée +
//! commutativités/renversements — extraits de `egraph.rs`.

use crate::children::map_children;
use crate::egraph::EClasses;
use crate::escore::pure;
use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

impl EClasses {
    /// Signature canonique : enfants → représentants, normalisée pour
    /// les opérateurs symétriques. Même signature ⇒ même valeur.
    pub(super) fn signature(&mut self, g: &Graph, i: NodeId) -> NodeKind {
        self.sig_depth(g, i, crate::egraph::MAX_SIG_DEPTH)
    }

    /// `depth` borne la récursion `-(-x)` (D6 — chaînes adversariales).
    pub(super) fn sig_depth(&mut self, g: &Graph, i: NodeId, depth: u32) -> NodeKind {
        let kind = map_children(g.kind(i), &mut |c| self.find(c));
        use NodeKind::*;
        match kind {
            // `==`/`≠` symétriques → enfants triés (purs seulement —
            // inverser l'ordre d'éval de f() == g() serait observable).
            Binary { op, lhs, rhs }
                if matches!(op, 5 | 6)
                    && pure(g, lhs)
                    && pure(g, rhs)
                    && lhs > rhs =>
            {
                Binary { op, lhs: rhs, rhs: lhs }
            }
            // Renversement : `a < b ≡ b > a`, `a <= b ≡ b >= a`.
            Binary { op: 7, lhs, rhs } if pure(g, lhs) && pure(g, rhs) => {
                Binary { op: 8, lhs: rhs, rhs: lhs }
            }
            Binary { op: 9, lhs, rhs } if pure(g, lhs) && pure(g, rhs) => {
                Binary { op: 10, lhs: rhs, rhs: lhs }
            }
            // `a * b ≡ b * a` (purs) : `*` est commutatif en Juv —
            // str/list × num donnent le même résultat ou la même
            // erreur dans les deux ordres (`+` non : "a"+"b").
            Binary { op: 2, lhs, rhs }
                if pure(g, lhs) && pure(g, rhs) && lhs > rhs =>
            {
                Binary { op: 2, lhs: rhs, rhs: lhs }
            }
            // `0 - x ≡ -x` : erreurs symétriques sur tout type
            // (`0 - "s"` et `-"s"` échouent ; i64::MIN aussi).
            // `Int(0)` seul : `0.0 - x` rendrait un float ≠ `-x`.
            Binary { op: 1, lhs, rhs } if matches!(g.kind(lhs), Int(0)) => {
                Unary { op: 0, operand: rhs }
            }
            // `-(-x) ≡ x` — la négation double s'annule (même domaine) :
            // la signature de `-(-x)` est celle de `x` directement.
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
            // `not (a cmp b) ≡ a cmp' b` — `not` n'évalue rien de
            // plus et la comparaison a le même domaine : sûr SANS
            // condition de pureté (exploration I-2).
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
            // `a + (-b) ≡ a - b` — mêmes évaluations dans le même
            // ordre (`a`, `b`, puis l'op) : sûr pour tout type.
            Binary { op: 0, lhs, rhs } => {
                if let Unary { op: 0, operand } = g.kind(self.find(rhs)) {
                    Binary { op: 1, lhs, rhs: *operand }
                } else {
                    Binary { op: 0, lhs, rhs }
                }
            }
            // `x if not c else y ≡ y if c else x` — `c` évalué une
            // fois dans les deux formes, branches échangées.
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
