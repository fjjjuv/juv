//! The GSP store: hash-consed DAG.
//!
//! `intern()` deduplicates: if an identical node exists, its
//! NodeId is returned. Result: `fib(n-1)` exists only once even if
//! it appears 10 times in the source — minimal memory, structural
//! equality = O(1).

use crate::node::{Node, NodeId, NodeKind};
use std::collections::HashMap;

/// Semantic graph: node table + dedup index.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    nodes: Vec<Node>,
    /// kind hash → NodeId (content-addressing)
    index: HashMap<NodeKind, NodeId>,
    /// root of the current module
    pub root: Option<NodeId>,
    /// Execution traces persisted with the graph (M4):
    /// fn → observed signatures. Feeds crystallization.
    pub traces: std::collections::BTreeMap<
        String,
        std::collections::BTreeSet<String>,
    >,
    /// Accumulated proofs (I-6): (fn, sig) → successful call count.
    /// Every traced execution that completes a call strengthens
    /// the proof "this signature holds" — testing = typing.
    pub proofs: std::collections::BTreeMap<(String, String), u64>,
    /// Errors as causal data (M6): (fn, sig, kind)
    /// → occurrence count. An observed error is a graph edge,
    /// not just a message: it survives across sessions.
    pub errs: std::collections::BTreeMap<(String, String, String), u64>,
    /// Learned cost (I-2): NodeId → observed evaluation count under
    /// `juv trace`. E-class extraction prefers the "hottest"
    /// member = the form the program actually exercised.
    pub costs: std::collections::BTreeMap<NodeId, u64>,
    /// Measured PPS costs (I-4): bound impl → (cumulative ns, call
    /// count). `capable` selection restarts informed across runs —
    /// round-robin probes do not restart each process.
    pub capcosts: std::collections::BTreeMap<String, (u64, u64)>,
    /// Sliding proof window (I-2): (fn, sig) →
    /// (event count, mask of the last 64 — bit=1 success).
    /// `escore` prefers it over lifetime counters when it exists.
    pub pwins: std::collections::BTreeMap<(String, String), (u64, u64)>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a node or returns the id of the existing identical
    /// node. NB: the span does not enter dedup (pure semantics).
    pub fn intern(&mut self, kind: NodeKind, line: u32) -> NodeId {
        if let Some(&id) = self.index.get(&kind) {
            return id;
        }
        let id = self.nodes.len() as NodeId;
        self.nodes.push(Node::new(kind.clone(), line));
        self.index.insert(kind, id);
        id
    }

    /// Node access.
    pub fn get(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn kind(&self, id: NodeId) -> &NodeKind {
        &self.nodes[id as usize].kind
    }

    /// Number of distinct nodes — the GSP's "memory" metric.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Dedup ratio: 1.0 = no duplicates removed.
    /// >1 = the graph compressed the program.
    pub fn dedup_ratio(&self, inserted: usize) -> f64 {
        if self.nodes.is_empty() {
            1.0
        } else {
            inserted as f64 / self.nodes.len() as f64
        }
    }

    /// Proof rings: `src` (newest) concatenated AFTER the events
    /// already kept — the mask keeps the last 64 in order
    /// (new events evict old ones).
    pub fn merge_pwin(
        &mut self,
        src: &std::collections::BTreeMap<(String, String), (u64, u64)>,
    ) {
        for (k, &(nn, nm)) in src {
            let e = self.pwins.entry(k.clone()).or_default();
            let keep = nn.min(64);
            e.1 = if keep >= 64 {
                nm
            } else {
                (e.1 << keep) | (nm & ((1u64 << keep) - 1))
            };
            e.0 = e.0.saturating_add(nn);
        }
    }

    /// Text dump of the graph (debug / `juv graph`).
    pub fn dump(&self) -> String {
        let mut s = String::new();
        for (i, n) in self.nodes.iter().enumerate() {
            s.push_str(&format!("%{i:4} L{}  {:?}\n", n.line, n.kind));
        }
        s
    }
}
