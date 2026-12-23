//! Lowering: AST (juv_syntax) → GSP (juv_gsp).
//!
//! This is where text becomes graph: every expression is interned,
//! so structurally deduplicated right at construction.

use crate::{Graph, Loc, NodeId, NodeKind};
use juv_syntax::{BinOp, Expr, ExprKind, Module, Stmt, StmtKind, UnOp};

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

fn lower_stmt(g: &mut Graph, s: &Stmt, file: u32) -> NodeId {
    let loc = Loc::new(file, s.span.line, s.span.col);
    let kind = match &s.kind {
        StmtKind::FnDef { name, params, defaults, star, kw, decorators, body } =>
            NodeKind::FnDef {
                name: name.clone(),
                params: params.clone(),
                defaults: defaults
                    .iter()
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
                arm_ids.push(g.intern_stmt(
                    NodeKind::MatchArm { pat: p, guard: gd, body: b },
                    loc,
                ));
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

fn block(g: &mut Graph, stmts: &[Stmt], file: u32) -> Vec<NodeId> {
    stmts.iter().map(|s| lower_stmt(g, s, file)).collect()
}

fn lower_expr(g: &mut Graph, e: &Expr, file: u32) -> NodeId {
    let loc = Loc::new(file, e.span.line, e.span.col);
    if let ExprKind::Try(inner) = &e.kind {
        // `e?` — none propagation (early return from the function)
        let id = lower_expr(g, inner, file);
        return g.intern_at(NodeKind::Propagate(id), loc);
    }
    let kind = match &e.kind {
        ExprKind::Int(v) => NodeKind::Int(*v),
        ExprKind::Float(v) => NodeKind::Float(v.to_bits()),
        ExprKind::Str(s) => NodeKind::Str(s.clone()),
        ExprKind::Bool(b) => NodeKind::Bool(*b),
        ExprKind::NoneLit => NodeKind::NoneLit,
        ExprKind::Ident(n) => NodeKind::Ident(n.clone()),
        ExprKind::Call { func, args } => NodeKind::Call {
            func: lower_expr(g, func, file),
            args: args.iter().map(|a| lower_expr(g, a, file)).collect(),
        },
        ExprKind::Binary { op, lhs, rhs } => NodeKind::Binary {
            op: binop_code(*op),
            lhs: lower_expr(g, lhs, file),
            rhs: lower_expr(g, rhs, file),
        },
        ExprKind::Unary { op, operand } => NodeKind::Unary {
            op: unop_code(*op),
            operand: lower_expr(g, operand, file),
        },
        ExprKind::List(items) => {
            NodeKind::List(items.iter().map(|i| lower_expr(g, i, file)).collect())
        }
        ExprKind::DictLit(pairs) => NodeKind::Dict(
            pairs
                .iter()
                .map(|(k, v)| (lower_expr(g, k, file), lower_expr(g, v, file)))
                .collect(),
        ),
        ExprKind::Index { obj, index } => NodeKind::Index {
            obj: lower_expr(g, obj, file),
            index: lower_expr(g, index, file),
        },
        ExprKind::Slice { obj, lo, hi, step } => NodeKind::Slice {
            obj: lower_expr(g, obj, file),
            lo: lo.as_ref().map(|e| lower_expr(g, e, file)),
            hi: hi.as_ref().map(|e| lower_expr(g, e, file)),
            step: step.as_ref().map(|e| lower_expr(g, e, file)),
        },
        ExprKind::FStr(parts) => NodeKind::FStr(
            parts
                .iter()
                .map(|p| match p {
                    juv_syntax::FPart::Lit(s) => {
                        g.intern_at(NodeKind::Str(s.clone()), loc)
                    }
                    juv_syntax::FPart::Expr(x) => lower_expr(g, x, file),
                })
                .collect(),
        ),
        ExprKind::ListComp { expr, vars, iter, cond } => NodeKind::LComp {
            expr: lower_expr(g, expr, file),
            vars: vars.clone(),
            iter: lower_expr(g, iter, file),
            cond: cond.as_ref().map(|c| lower_expr(g, c, file)),
        },
        ExprKind::SetLit(items) => NodeKind::Set(
            items.iter().map(|e| lower_expr(g, e, file)).collect(),
        ),
        ExprKind::SetComp { expr, vars, iter, cond } => NodeKind::SComp {
            expr: lower_expr(g, expr, file),
            vars: vars.clone(),
            iter: lower_expr(g, iter, file),
            cond: cond.as_ref().map(|c| lower_expr(g, c, file)),
        },
        ExprKind::DictComp { k, v, vars, iter, cond } => NodeKind::DComp {
            k: lower_expr(g, k, file),
            v: lower_expr(g, v, file),
            vars: vars.clone(),
            iter: lower_expr(g, iter, file),
            cond: cond.as_ref().map(|c| lower_expr(g, c, file)),
        },
        ExprKind::Ternary { cond, then, else_ } => NodeKind::Ternary {
            cond: lower_expr(g, cond, file),
            then: lower_expr(g, then, file),
            else_: lower_expr(g, else_, file),
        },
        ExprKind::CmpChain { first, ops } => NodeKind::CmpChain {
            first: lower_expr(g, first, file),
            ops: ops
                .iter()
                .map(|(op, e)| (*op as u8, lower_expr(g, e, file)))
                .collect(),
        },
        ExprKind::Lambda { params, body } => NodeKind::Lambda {
            params: params.clone(),
            body: lower_expr(g, body, file),
        },
        ExprKind::Attr { obj, name } => NodeKind::Attr {
            obj: lower_expr(g, obj, file),
            name: name.clone(),
        },
        ExprKind::MethodCall { obj, name, args } => NodeKind::MethodCall {
            obj: lower_expr(g, obj, file),
            name: name.clone(),
            args: args.iter().map(|a| lower_expr(g, a, file)).collect(),
        },
        ExprKind::Spread(e) => NodeKind::Spread(lower_expr(g, e, file)),
        ExprKind::Kwarg { name, value } => NodeKind::Kwarg {
            name: name.clone(),
            value: lower_expr(g, value, file),
        },
        ExprKind::KwSpread(e) => NodeKind::KwSpread(lower_expr(g, e, file)),
        ExprKind::Try(_) => unreachable!(),
    };
    g.intern_at(kind, loc)
}

fn binop_code(op: BinOp) -> u8 {
    op as u8
}

fn unop_code(op: UnOp) -> u8 {
    op as u8
}
