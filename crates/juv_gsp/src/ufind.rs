//! Union-find sur les NodeId d'un graphe — cœur des e-classes (M3).
//! Représentant = plus petit id de la classe (canonique et stable).
//! `size` = taille par représentant — D6 : refus de fusion > MAX_CLASS.

use crate::node::NodeId;

/// Taille maximale d'une e-class — borne mémoire/temps (D6).
pub const MAX_CLASS: u32 = 4096;

pub struct UFind {
    parent: Vec<u32>,
    size: Vec<u32>,
}

impl UFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n as u32).collect(),
            size: vec![1; n],
        }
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

    /// Fusionne ; représentant = min des ids. D6 : refuse si la classe
    /// fusionnée dépasserait MAX_CLASS.
    pub fn union(&mut self, a: NodeId, b: NodeId) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        let sz = self.size[ra as usize] + self.size[rb as usize];
        if ra == rb || sz > MAX_CLASS {
            return false;
        }
        let (lo, hi) = (ra.min(rb) as usize, ra.max(rb) as usize);
        self.size[lo] += self.size[hi];
        self.parent[hi] = lo as u32;
        true
    }

    /// Nombre de classes distinctes.
    pub fn n_classes(&mut self) -> usize {
        (0..self.parent.len() as u32)
            .filter(|&i| self.find(i) == i)
            .count()
    }
}
