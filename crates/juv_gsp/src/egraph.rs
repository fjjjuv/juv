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

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};
use crate::ufind::UFind;
use std::collections::HashMap;

/// Bornes D6 : convergence du point fixe (atteint en quelques tours
/// en pratique) + profondeur de récursion `-(-x)` des signatures.
const MAX_ITERS: usize = 64;
pub(super) const MAX_SIG_DEPTH: u32 = 64;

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
}
