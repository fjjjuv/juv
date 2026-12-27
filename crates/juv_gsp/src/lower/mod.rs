//! Lowering: AST (juv_syntax) → GSP (juv_gsp).
//!
//! This is where text becomes graph: every expression is interned,
//! so structurally deduplicated right at construction.

use crate::{Graph, Loc, NodeId, NodeKind};
use juv_syntax::{BinOp, Module, Stmt, UnOp};

mod expr;
mod stmt;
mod stmt2;

use stmt::lower_stmt;

/// Converts an AST module into a GSP. Returns the root.
pub fn lower_module(g: &mut Graph, m: &Module) -> NodeId {
    lower_module_at(g, m, 0)
}

/// `lower_module` for a file already registered in `g.files` —
/// every node carries `Loc{file, line, col}` for diagnostics.
pub fn lower_module_at(g: &mut Graph, m: &Module, file: u32) -> NodeId {
    let stmts: Vec<NodeId> = m.stmts.iter().map(|s| lower_stmt(g, s, file)).collect();
    let id = g.intern_at(NodeKind::Module(stmts), Loc::new(file, 0, 0));
    g.root = Some(id);
    id
}

fn block(g: &mut Graph, stmts: &[Stmt], file: u32) -> Vec<NodeId> {
    stmts.iter().map(|s| lower_stmt(g, s, file)).collect()
}

fn binop_code(op: BinOp) -> u8 {
    op as u8
}

fn unop_code(op: UnOp) -> u8 {
    op as u8
}
