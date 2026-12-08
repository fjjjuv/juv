//! juv_gsp — Graphe Sémantique Persistant.
//!
//! Cœur de l'invention I-1 : le programme n'est pas un AST jetable mais
//! un DAG **hash-consé** : chaque sous-expression identique n'existe
//! qu'une fois, identifiée par son contenu (content-addressed).
//!
//! Conséquences directes :
//! - déduplication structurelle gratuite (mémoire faible : objectif 8 Go),
//! - cache de compilation/incrémentalité parfaite à terme,
//! - le graphe mémorise traces et preuves entre sessions (jalon M1+).

pub mod children;
pub mod egraph;
mod erebuild;
mod esig;
mod escore;
pub mod graph;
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
pub use lower::lower_module;
pub use node::{NodeId, NodeKind};
pub use poly::{analyze as poly_analyze, Dep, Nest};
pub use poly3::report as poly_report;
pub use rewrite::{explore, merge_explored, optimize};
