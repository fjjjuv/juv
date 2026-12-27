//! `lower_stmt` tail — FFI decls, M6 contract blocks, `del`
//! (split from stmt.rs — the ≤150-line house rule).
use super::{block, expr::lower_expr};
use crate::{Graph, Loc, NodeId, NodeKind};
use juv_syntax::{Stmt, StmtKind};

pub(super) fn lower_tail(g: &mut Graph, s: &Stmt, file: u32) -> NodeId {
    let loc = Loc::new(file, s.span.line, s.span.col);
    let kind = match &s.kind {
        StmtKind::ForeignStruct { lib, name, fields } => {
            NodeKind::ForeignStruct {
                lib: lib.clone(),
                name: name.clone(),
                fields: fields.clone(),
            }
        }
        StmtKind::Foreign { lib, name, params, ret } => NodeKind::Foreign {
            lib: lib.clone(),
            name: name.clone(),
            params: params.clone(),
            ret: ret.clone(),
        },
        StmtKind::Requires { body } => NodeKind::Requires(block(g, body, file)),
        StmtKind::Ensures { body } => NodeKind::Ensures(block(g, body, file)),
        StmtKind::State { body } => NodeKind::State(block(g, body, file)),
        StmtKind::Del { targets } => NodeKind::Del {
            targets: targets.iter().map(|e| lower_expr(g, e, file)).collect(),
        },
        _ => unreachable!("lower_tail: not a tail statement"),
    };
    g.intern_stmt(kind, loc)
}
