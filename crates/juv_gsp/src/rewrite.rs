//! GSP rewriting — first building block of e-classes (D5):
//! `optimize(g)` rebuilds the graph applying **safe** rules
//! bottom-up (children already simplified).
//!
//! ⚠️ Juv is dynamically typed: `x + 0 → x` would be FALSE (`"a" + 0`
//! is a runtime error; `l * 1` ≠ `l` in identity). We only fold
//! **literal** operands and constant conditions — same values, same
//! types, same effects: strictly equal semantics.

use crate::children::map_children;
use crate::graph::Graph;
use crate::node::NodeId;

/// Rebuilds the graph: constant folding + equivalence growth
/// (I-2) + equality saturation → canonical extraction guided by
/// learned cost.
pub fn optimize(g: &Graph) -> Graph {
    explore(g).0
}

/// Full `optimize` + artifacts for the background worker (I-2):
/// explored graph, **composed** old→new id map (to translate
/// `costs`), class count (report).
pub fn explore(g: &Graph) -> (Graph, Vec<u32>, usize) {
    let (folded, mf) = fold_map(g);
    let mut ec = crate::egraph::EClasses::saturate(&folded);
    let n = ec.n_classes();
    let (og, mr) = ec.rebuild_map(&folded);
    // Compose g → folded → explored.
    let map = (0..g.len() as u32)
        .map(|i| mr[mf[i as usize] as usize])
        .collect();
    (og, map, n)
}

/// I-2 — after the worker's `join`: transplants runtime metadata
/// (traces/proofs/errors/windows) from the evaluated graph into
/// the explored one, translating `costs` through the map.
/// Call right before `.gspdb` persistence.
pub fn merge_explored(g: &mut Graph, pg: &mut Graph, xmap: &[u32]) {
    pg.traces = std::mem::take(&mut g.traces);
    pg.proofs = std::mem::take(&mut g.proofs);
    pg.errs = std::mem::take(&mut g.errs);
    pg.pwins = std::mem::take(&mut g.pwins);
    pg.capcosts = std::mem::take(&mut g.capcosts);
    for (t, n) in std::mem::take(&mut g.costs) {
        if let Some(&d) = xmap.get(t as usize) {
            *pg.costs.entry(d).or_insert(0) += n;
        }
    }
}

/// Pass 1: bottom-up folding of literals and constant conditions.
pub fn fold(g: &Graph) -> Graph {
    fold_map(g).0
}

/// `fold` + old→new id map (I-2 composition).
pub fn fold_map(g: &Graph) -> (Graph, Vec<u32>) {
    let mut out = Graph::new();
    let mut map = vec![0u32; g.len()];
    for i in 0..g.len() {
        let node = g.get(i as NodeId);
        let kind = map_children(&node.kind, &mut |c| map[c as usize]);
        let kind = crate::rfold::simplify(kind, &mut out);
        map[i] = out.intern_at(kind, node.span);
    }
    out.root = g.root.map(|r| map[r as usize]);
    (out, map)
}
