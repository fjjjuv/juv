//! Union-find over a graph's NodeIds — e-class core (M3).
//! Representative = smallest id of the class (canonical, stable).
//! `size` = per-representative size — D6: refuse merge > MAX_CLASS.

use crate::node::NodeId;

/// Maximum e-class size — memory/time bound (D6).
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

    /// Representative of `i`'s class (path compression).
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

    /// Merges; representative = min of the ids. D6: refuses if the
    /// merged class would exceed MAX_CLASS.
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

    /// Number of distinct classes.
    pub fn n_classes(&mut self) -> usize {
        (0..self.parent.len() as u32)
            .filter(|&i| self.find(i) == i)
            .count()
    }
}
