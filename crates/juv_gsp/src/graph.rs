//! The GSP store: hash-consed DAG.
//!
//! `intern()` deduplicates: if an identical node exists, its
//! NodeId is returned. Result: `fib(n-1)` exists only once even if
//! it appears 10 times in the source — minimal memory, structural
//! equality = O(1).

use crate::node::{Loc, Node, NodeId, NodeKind};
use std::collections::HashMap;

/// Semantic graph: node table + dedup index.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    nodes: Vec<Node>,
    /// kind hash → NodeId (content-addressing)
    index: HashMap<NodeKind, NodeId>,
    /// root of the current module
    pub root: Option<NodeId>,
    /// Source files table — `Loc.file` indexes here (`0` = unknown
    /// or `<input>`). Lowered `import`s register their path, so an
    /// error in a dependency names the right file.
    pub files: Vec<String>,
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
    /// node. NB: the span does not enter dedup (pure semantics) —
    /// for dedup'd exprs the FIRST occurrence's span wins.
    pub fn intern(&mut self, kind: NodeKind, line: u32) -> NodeId {
        self.intern_at(kind, Loc::line(line))
    }

    /// `intern` with a full position (file + line + col).
    pub fn intern_at(&mut self, kind: NodeKind, span: Loc) -> NodeId {
        if let Some(&id) = self.index.get(&kind) {
            return id;
        }
        let id = self.nodes.len() as NodeId;
        self.nodes.push(Node::new(kind.clone(), span));
        self.index.insert(kind, id);
        id
    }

    /// Statement-level intern: NO dedup. Two identical statements
    /// must keep distinct NodeIds — otherwise an error on the 2nd
    /// occurrence would report the 1st's position (`x = 0` twice).
    /// The dedup index is untouched (stmts are not expr keys).
    pub fn intern_stmt(&mut self, kind: NodeKind, span: Loc) -> NodeId {
        let id = self.nodes.len() as NodeId;
        self.nodes.push(Node::new(kind, span));
        id
    }

    /// Persist decode: ONE node per serialized record — the file
    /// is already dedup'd, so the graph rebuilds 1:1 (two `pass`
    /// at different lines stay distinct). The index maps kind →
    /// first occurrence, matching `intern`'s first-wins rule.
    pub fn restore(&mut self, kind: NodeKind, line: u32) -> NodeId {
        let id = self.nodes.len() as NodeId;
        self.index.entry(kind.clone()).or_insert(id);
        self.nodes.push(Node::new(kind, Loc::line(line)));
        id
    }

    /// Registers a source file → `Loc.file` index (dedup'd by path).
    pub fn file_idx(&mut self, path: &str) -> u32 {
        match self.files.iter().position(|f| f == path) {
            Some(i) => i as u32,
            None => {
                self.files.push(path.to_string());
                (self.files.len() - 1) as u32
            }
        }
    }

    /// `Loc.file` → path (empty string when unknown/out of range).
    pub fn file_of(&self, idx: u32) -> &str {
        self.files.get(idx as usize).map(String::as_str).unwrap_or("")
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

    /// Text dump of the graph (debug / `juv graph`).
    pub fn dump(&self) -> String {
        let mut s = String::new();
        for (i, n) in self.nodes.iter().enumerate() {
            s.push_str(&format!("%{i:4} L{}  {:?}\n", n.span.line, n.kind));
        }
        s
    }
}
