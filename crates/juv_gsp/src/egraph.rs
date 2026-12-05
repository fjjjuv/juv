//! E-classes — M3 v0 : union-find + fermeture de congruence.
//!
//! Deux nœuds sont dans la même e-class s'ils dénotent la même valeur.
//! `saturate` boucle jusqu'à point fixe ; `rebuild` extrait le graphe
//! canonique (chaque enfant remplacé par le représentant de sa classe).
//!
//! ⚠️ Même prudence que `rewrite` : Juv est dynamiquement typé et les
//! opérandes peuvent avoir des effets de bord → la symétrie n'est
//! appliquée qu'aux opérandes **purs** (littéraux, identifiants) et aux
//! opérateurs réellement symétriques (`==`, `≠`, comparaisons renversées).
//! `a + b ≡ b + a` est FAUX ("a"+"b" ≠ "b"+"a") — jamais appliqué.

use crate::children::map_children;
use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};
use std::collections::HashMap;

/// Union-find sur les NodeId d'un graphe. Représentant = plus petit
/// id de la classe (canonique et stable, pas de union par rang).
pub struct EClasses {
    parent: Vec<u32>,
}

impl EClasses {
    /// Saturate : signatures canoniques jusqu'à point fixe — deux nœuds
    /// de même signature dénotent la même valeur → union.
    pub fn saturate(g: &Graph) -> Self {
        let mut ec = Self { parent: (0..g.len() as u32).collect() };
        loop {
            let mut sig: HashMap<NodeKind, u32> = HashMap::new();
            let mut changed = false;
            for i in 0..g.len() as u32 {
                let s = ec.signature(g, i);
                match sig.entry(s) {
                    std::collections::hash_map::Entry::Occupied(o) => {
                        changed |= ec.union(i, *o.get())
                    }
                    std::collections::hash_map::Entry::Vacant(v) => {
                        v.insert(i);
                    }
                }
            }
            if !changed {
                break;
            }
        }
        ec
    }

    /// Représentant de la classe de `i` (compression de chemin).
    pub fn find(&mut self, i: NodeId) -> NodeId {
        let mut r = i;
        while self.parent[r as usize] != r {
            r = self.parent[r as usize];
        }
        let mut c = i;
        while self.parent[c as usize] != r {
            let n = self.parent[c as usize];
            self.parent[c as usize] = r;
            c = n;
        }
        r
    }

    /// Fusionne deux classes ; le représentant = min des ids.
    fn union(&mut self, a: NodeId, b: NodeId) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        self.parent[ra.max(rb) as usize] = ra.min(rb);
        true
    }

    /// Nombre de classes distinctes.
    pub fn n_classes(&mut self) -> usize {
        let mut n = 0;
        for i in 0..self.parent.len() as u32 {
            n += (self.find(i) == i) as usize;
        }
        n
    }

    /// Signature canonique : enfants → représentants, normalisée pour
    /// les opérateurs symétriques. Même signature ⇒ même valeur.
    fn signature(&mut self, g: &Graph, i: NodeId) -> NodeKind {
        let kind = map_children(g.kind(i), &mut |c| self.find(c));
        use NodeKind::*;
        match kind {
            // `==`/`≠` : symétriques → enfants triés (purs seulement :
            // `f() == g()` vs `g() == f()` inverserait l'ordre d'éval).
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
            // `-(-x) ≡ x` — la négation double s'annule (même domaine) :
            // la signature de `-(-x)` est celle de `x` directement.
            Unary { op: 0, operand } => match g.kind(self.find(operand)) {
                Unary { op: 0, operand: y } => {
                    let y = self.find(*y);
                    self.signature(g, y)
                }
                _ => Unary { op: 0, operand },
            },
            k => k,
        }
    }

    /// Extraction canonique : chaque nœud devient le kind de son
    /// représentant, enfants remappés. Enfants < parent (hash-consing)
    /// → le mapping bottom-up est correct.
    pub fn rebuild(&mut self, g: &Graph) -> Graph {
        let mut out = Graph::new();
        let mut map = vec![0u32; g.len()];
        for i in 0..g.len() as u32 {
            let rep = self.find(i);
            let kind =
                map_children(g.kind(rep), &mut |c| map[self.find(c) as usize]);
            map[i as usize] = out.intern(kind, g.get(rep).line);
        }
        out.root = g.root.map(|r| map[self.find(r) as usize]);
        out
    }
}

/// Opérande pure : littéral ou ident (pas d'effet de bord connu —
/// Call/MethodCall/Index exclus).
fn pure(g: &Graph, id: NodeId) -> bool {
    use NodeKind::*;
    matches!(
        g.kind(id),
        Int(_) | Float(_) | Str(_) | Bool(_) | NoneLit | Ident(_)
    )
}
