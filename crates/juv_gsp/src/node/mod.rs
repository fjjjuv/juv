//! GSP nodes. A NodeId = index into the store; two structurally
//! identical nodes share the same NodeId (hash-consing).

/// Node identifier = position in the graph store.
pub type NodeId = u32;

/// Source position of a node: file index (into `Graph::files`),
/// line and column — all 1-based, 0 = unknown (persisted graphs
/// keep only the line).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Loc {
    pub file: u32,
    pub line: u32,
    pub col: u32,
}

impl Loc {
    pub fn new(file: u32, line: u32, col: u32) -> Self {
        Self { file, line, col }
    }

    /// Line-only position (persisted nodes, internal exprs).
    pub fn line(line: u32) -> Self {
        Self { file: 0, line, col: 0 }
    }
}

mod kind;
pub use kind::NodeKind;

/// A node with metadata (source span, future: traces, proofs).
///
/// `line` is kept as its own field — the codebase reads
/// `node.line` in ~100 places; `span.line` mirrors it
/// (invariant enforced by `new`). New code should read `span`
/// for the full `file:line:col`.
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: NodeKind,
    pub line: u32,
    /// Full position: file index (into `Graph::files`) + col.
    /// `Loc.line` always equals `line`.
    pub span: Loc,
}

impl Node {
    pub fn new(kind: NodeKind, span: Loc) -> Self {
        Self { kind, line: span.line, span }
    }
}
