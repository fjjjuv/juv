//! juv_gsp — Persistent Semantic Graph.
//!
//! Core of invention I-1: the program is not a throwaway AST but a
//! **hash-consed** DAG: each identical sub-expression exists only
//! once, identified by its content (content-addressed).
//!
//! Direct consequences:
//! - free structural dedup (low memory: 8 GB goal),
//! - compilation cache / perfect incrementality eventually,
//! - the graph remembers traces and proofs across sessions (M1+).

pub mod children;
pub mod egraph;
mod erebuild;
mod esig;
mod escore;
pub mod graph;
mod graph2;
pub mod lower;
pub mod node;
pub mod persist;
pub mod poly;
mod poly2;
mod poly3;
pub mod rewrite;
mod rfold;
pub mod ufind;

pub use graph::Graph;
pub use lower::{lower_module, lower_module_at};
pub use node::{Loc, NodeId, NodeKind};
pub use poly::{analyze as poly_analyze, Dep, Nest};
pub use poly3::report as poly_report;
pub use rewrite::{explore, merge_explored, optimize};
