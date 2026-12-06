//! E-classes — M3 v0 : union-find (`UFind`) + fermeture de congruence.
//!
//! Deux nœuds sont dans la même e-class s'ils dénotent la même valeur.
//! `saturate` boucle jusqu'à point fixe ; `rebuild` extrait le graphe
//! canonique (chaque enfant remplacé par le représentant de sa classe).
//!
//! ⚠️ Prudence `rewrite` : Juv est dynamiquement typé → symétrie sur
//! opérandes **purs** seulement ; `a + b ≡ b + a` est FAUX ("a"+"b"
//! ≠ "b"+"a") — jamais appliqué.
//!
//! Budget D6 : itérations de point fixe et récursion de signature
//! plafonnées (graphes adversariaux) ; MAX_CLASS dans `ufind`.

use crate::children::map_children;
use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};
use crate::escore::{pure, score};
use crate::ufind::UFind;
use std::collections::HashMap;

/// Bornes D6 : convergence du point fixe (atteint en quelques tours
/// en pratique) + profondeur de récursion `-(-x)` des signatures.
const MAX_ITERS: usize = 64;
const MAX_SIG_DEPTH: u32 = 64;

/// E-classes d'un graphe : saturées par congruence, extraites canoniques.
pub struct EClasses {
    uf: UFind,
}

impl EClasses {
    /// Saturate : signatures canoniques jusqu'à point fixe — deux nœuds
    /// de même signature → union.
    pub fn saturate(g: &Graph) -> Self {
        let mut ec = Self { uf: UFind::new(g.len()) };
        for _ in 0..MAX_ITERS {
            let mut sig: HashMap<NodeKind, u32> = HashMap::new();
            let mut changed = false;
            for i in 0..g.len() as u32 {
                let s = ec.signature(g, i);
                match sig.entry(s) {
                    std::collections::hash_map::Entry::Occupied(o) => {
                        changed |= ec.uf.union(i, *o.get())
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

    /// Représentant de la classe de `i`.
    pub fn find(&mut self, i: NodeId) -> NodeId {
        self.uf.find(i)
    }

    /// Nombre de classes distinctes.
    pub fn n_classes(&mut self) -> usize {
        self.uf.n_classes()
    }

    /// Signature canonique : enfants → représentants, normalisée pour
    /// les opérateurs symétriques. Même signature ⇒ même valeur.
    fn signature(&mut self, g: &Graph, i: NodeId) -> NodeKind {
        self.sig_depth(g, i, MAX_SIG_DEPTH)
    }

    /// `depth` borne la récursion `-(-x)` (D6 — chaînes adversariales).
    fn sig_depth(&mut self, g: &Graph, i: NodeId, depth: u32) -> NodeKind {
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
            k => k,
        }
    }

    /// Extraction : chaque nœud devient le kind du membre **choisi**
    /// de sa classe — le plus « chaud » selon le coût appris
    /// (`g.costs`, I-2 : forme déjà exercée = souvent déjà
    /// cristallisée/partagée) ; sans données → représentant uf.
    pub fn rebuild(&mut self, g: &Graph) -> Graph {
        // Classe → membre préféré : celui que les traces réelles
        // ont le plus évalué (`g.costs`, I-2 — « la forme que le
        // programme exerce vraiment »). Égalité/sans données → le
        // premier (canonique historique).
        let mut best: HashMap<u32, u32> = HashMap::new();
        for i in 0..g.len() as u32 {
            let rep = self.find(i);
            let cur = best.get(&rep).copied();
            let pick = match cur {
                None => rep,
                Some(b) => {
                    let (ci, cb) = (score(g, i), score(g, b));
                    if ci > cb { i } else { b }
                }
            };
            best.insert(rep, pick);
        }
        let mut out = Graph::new();
        let mut map = vec![0u32; g.len()];
        for i in 0..g.len() as u32 {
            let rep = self.find(i);
            let pick = best.get(&rep).copied().unwrap_or(rep);
            let kind =
                map_children(g.kind(pick), &mut |c| map[self.find(c) as usize]);
            map[i as usize] = out.intern(kind, g.get(pick).line);
        }
        out.root = g.root.map(|r| map[self.find(r) as usize]);
        out
    }
}
