//! `lower_stmt` — AST statements → GSP nodes (split from lower.rs).
use super::{block, expr::lower_expr};
use crate::{Graph, Loc, NodeId, NodeKind};
use juv_syntax::{Stmt, StmtKind};

pub(super) fn lower_stmt(g: &mut Graph, s: &Stmt, file: u32) -> NodeId {
    let loc = Loc::new(file, s.span.line, s.span.col);
    let kind = match &s.kind {
        StmtKind::FnDef { name, params, defaults, star, kw, decorators, body } =>
            NodeKind::FnDef {
                name: name.clone(),
                params: params.clone(),
                defaults: defaults.iter()
                    .map(|d| d.as_ref().map(|e| lower_expr(g, e, file)))
                    .collect(),
                star: star.clone(),
                kw: kw.clone(),
                decorators: decorators.iter().map(|d| lower_expr(g, d, file)).collect(),
                body: body.iter().map(|st| lower_stmt(g, st, file)).collect(),
            },
        StmtKind::Global(names) => NodeKind::Global(names.clone()),
        StmtKind::With { expr, name, body } => NodeKind::With {
            expr: lower_expr(g, expr, file),
            name: name.clone(),
            body: block(g, body, file),
        },
        StmtKind::Return(e) => NodeKind::Return(lower_expr(g, e, file)),
        StmtKind::Assign { name, mutable, value } => NodeKind::Assign {
            name: name.clone(),
            mutable: *mutable,
            value: lower_expr(g, value, file),
        },
        StmtKind::Match { subject, arms } => {
            let mut arm_ids = Vec::new();
            for (pat, guard, body) in arms {
                let p = lower_expr(g, pat, file);
                let gd = guard.as_ref().map(|e| lower_expr(g, e, file));
                let b = block(g, body, file);
                let m = NodeKind::MatchArm { pat: p, guard: gd, body: b };
                arm_ids.push(g.intern_stmt(m, loc));
            }
            NodeKind::Match {
                subject: lower_expr(g, subject, file),
                arms: arm_ids,
            }
        }
        StmtKind::If { arms, else_ } => {
            let mut arm_ids = Vec::new();
            for (cond, body) in arms {
                let c = lower_expr(g, cond, file);
                let b = block(g, body, file);
                arm_ids.push(g.intern_stmt(NodeKind::Arm { cond: c, body: b }, loc));
            }
            NodeKind::If {
                arms: arm_ids,
                else_: else_.as_ref().map(|b| block(g, b, file)).unwrap_or_default(),
            }
        }
        StmtKind::IndexAssign { target, index, value } => NodeKind::IndexAssign {
            target: lower_expr(g, target, file),
            index: lower_expr(g, index, file),
            value: lower_expr(g, value, file),
        },
        StmtKind::While { cond, body, else_ } => NodeKind::While {
            cond: lower_expr(g, cond, file),
            body: block(g, body, file),
            else_: else_.as_ref().map(|b| block(g, b, file)).unwrap_or_default(),
        },
        StmtKind::For { vars, iter, body, else_ } => NodeKind::For {
            vars: vars.clone(),
            iter: lower_expr(g, iter, file),
            body: block(g, body, file),
            else_: else_.as_ref().map(|b| block(g, b, file)).unwrap_or_default(),
        },
        StmtKind::Unpack { names, value } => NodeKind::Unpack {
            names: names.clone(),
            value: lower_expr(g, value, file),
        },
        StmtKind::MultiAssign { names, mutable, value } => NodeKind::MultiAssign {
            names: names.clone(),
            mutable: *mutable,
            value: lower_expr(g, value, file),
        },
        StmtKind::Seq { body } => NodeKind::Seq { body: block(g, body, file) },
        StmtKind::Assert { cond, msg } => NodeKind::Assert {
            cond: lower_expr(g, cond, file),
            msg: msg.as_ref().map(|m| lower_expr(g, m, file)),
        },
        StmtKind::Expr(e) => NodeKind::ExprStmt(lower_expr(g, e, file)),
        StmtKind::Break => NodeKind::Break,
        StmtKind::Continue => NodeKind::Continue,
        StmtKind::Pass => NodeKind::Pass,
        StmtKind::Try { body, excepts, finally_ } => {
            let mut xps = Vec::new();
            for c in excepts {
                let ty = c.ty.as_ref().map(|e| lower_expr(g, e, file));
                let b = block(g, &c.body, file);
                xps.push(g.intern_stmt(
                    NodeKind::Xcp { ty, name: c.name.clone(), body: b },
                    loc,
                ));
            }
            NodeKind::Try {
                body: block(g, body, file),
                excepts: xps,
                finally_: finally_.as_ref().map(|b| block(g, b, file)).unwrap_or_default(),
            }
        }
        StmtKind::Raise(e) => NodeKind::Raise(lower_expr(g, e, file)),
        StmtKind::Yield(e) => NodeKind::Yield(lower_expr(g, e, file)),
        StmtKind::Class { name, base, decorators, body } => NodeKind::Class {
            name: name.clone(),
            base: base.as_ref().map(|b| lower_expr(g, b, file)),
            decorators: decorators.iter().map(|d| lower_expr(g, d, file)).collect(),
            body: body.iter().map(|s| lower_stmt(g, s, file)).collect(),
        },
        StmtKind::AttrAssign { obj, name, value } => NodeKind::AttrAssign {
            obj: lower_expr(g, obj, file),
            name: name.clone(),
            value: lower_expr(g, value, file),
        },
        StmtKind::FromImport { path, names } => NodeKind::FromImport {
            path: path.clone(),
            names: names.clone(),
        },
        StmtKind::Import { path, alias } => NodeKind::Import {
            path: path.clone(),
            alias: alias.clone(),
        },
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
    };
    g.intern_stmt(kind, loc)
}

