//! Canonical extraction (`rebuild`) — each node becomes the
//! kind of the **chosen** member of its class: the "hottest"
//! per learned cost (`g.costs`, I-2: an already-exercised form
//! is often already crystallized/shared); no data → uf rep.
//! `rebuild_map` also yields the old→new id correspondence
//! (the exploration worker translates NodeId `costs` maps with it).

use crate::children::map_children;
use crate::egraph::EClasses;
use crate::escore::score;
use crate::graph::Graph;
use std::collections::HashMap;

impl EClasses {
    /// Extraction: the chosen member per class is the one the
    /// traces evaluated the most (`g.costs` crossed with I-6 proofs).
    pub fn rebuild(&mut self, g: &Graph) -> Graph {
        self.rebuild_map(g).0
    }

    /// `rebuild` + the old→new id map (I-2: the exploration
    /// worker translates NodeId `costs` maps with it).
    pub fn rebuild_map(&mut self, g: &Graph) -> (Graph, Vec<u32>) {
        // Class → preferred member: the one real traces evaluated
        // the most. Tie/no data → the first.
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
            map[i as usize] = out.intern_at(kind, g.get(pick).span);
        }
        out.root = g.root.map(|r| map[self.find(r) as usize]);
        (out, map)
    }
}
