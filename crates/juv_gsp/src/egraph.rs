//! E-classes — M3 v0: union-find (`UFind`) + congruence closure.
//!
//! Two nodes are in the same e-class if they denote the same value.
//! `saturate` loops until fixpoint; `rebuild` extracts the canonical
//! graph (each child replaced by its class representative).
//!
//! ⚠️ `rewrite` caution: Juv is dynamically typed → symmetry on
//! **pure** operands only; `a + b ≡ b + a` is FALSE ("a"+"b"
//! ≠ "b"+"a") — never applied.
//!
//! D6 budget: fixpoint iterations and signature recursion are
//! capped (adversarial graphs); MAX_CLASS in `ufind`.

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};
use crate::ufind::UFind;
use std::collections::HashMap;

/// D6 bounds: fixpoint convergence (reached in a few rounds in
/// practice) + `-(-x)` recursion depth of signatures.
const MAX_ITERS: usize = 64;
pub(super) const MAX_SIG_DEPTH: u32 = 64;

/// E-classes of a graph: congruence-saturated, canonically extracted.
pub struct EClasses {
    uf: UFind,
}

impl EClasses {
    /// Saturate: canonical signatures until fixpoint — two nodes
    /// with the same signature → union.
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

    /// Representative of `i`'s class.
    pub fn find(&mut self, i: NodeId) -> NodeId {
        self.uf.find(i)
    }

    /// Number of distinct classes.
    pub fn n_classes(&mut self) -> usize {
        self.uf.n_classes()
    }
}
