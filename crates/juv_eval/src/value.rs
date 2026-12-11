//! Value alias + function table.
//!
//! The value itself lives in `juv_rt::RtValue` (clean boundary:
//! the runtime stays independent of the evaluator, TMAD-ready).

use juv_gsp::NodeId;
use std::sync::Arc;

/// Convenience alias: the runtime value.
pub type Value = juv_rt::RtValue;

/// Clé de cache `memoize` — string → `RtKey` (DX.2).
pub fn memo_key(s: &str) -> juv_rt::RtKey {
    juv_rt::RtKey::Str(s.to_string())
}

/// Function definition extracted from the GSP (collect pass).
#[derive(Debug)]
pub struct FnDef {
    /// Source FnDef node — stable identity (the NAME isn't unique:
    /// méthodes de classes ou fns de modules peuvent se répéter).
    pub node: NodeId,
    pub name: String,
    pub params: Vec<String>,
    /// Default values: 1:1 with params (None = required param).
    pub defaults: Arc<[Option<NodeId>]>,
    /// `def f(*rest)` — collects excess positional args.
    pub star: Option<String>,
    /// `def f(**kw)` — collects unknown kwargs into a dict.
    pub kw: Option<String>,
    pub body: Arc<[NodeId]>,
    /// Contains a `yield` → eager generator (returns the list).
    pub gen: bool,
    /// `@static` decorator: explicit crystallization — the fn is
    /// a C codegen candidate even under the `HOT` heat threshold
    /// (the dev declares the hot path; still-monomorphic sig
    /// requise).
    pub static_: bool,
}
