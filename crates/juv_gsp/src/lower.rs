//! Lowering : AST (juv_syntax) → GSP (juv_gsp).
//!
//! C'est ici que le texte devient graphe : chaque expression est
//! internée, donc dédupliquée structurellement dès la construction.

use crate::{Graph, NodeId, NodeKind};
use juv_syntax::{BinOp, Expr, ExprKind, Module, Stmt, StmtKind, UnOp};

/// Convertit un module AST en GSP. Retourne la racine.
pub fn lower_module(g: &mut Graph, m: &Module) -> NodeId {
    let stmts: Vec<NodeId> = m.stmts.iter().map(|s| lower_stmt(g, s)).collect();
    let id = g.intern(NodeKind::Module(stmts), 0);
    g.root = Some(id);
    id
}

fn lower_stmt(g: &mut Graph, s: &Stmt) -> NodeId {
    let line = s.span.line;
    let kind = match &s.kind {
        StmtKind::FnDef { name, params, defaults, star, kw, decorators, body } =>
            NodeKind::FnDef {
                name: name.clone(),
                params: params.clone(),
                defaults: defaults
                    .iter()
                    .map(|d| d.as_ref().map(|e| lower_expr(g, e)))
                    .collect(),
                star: star.clone(),
                kw: kw.clone(),
                decorators: decorators.iter().map(|d| lower_expr(g, d)).collect(),
                body: body.iter().map(|st| lower_stmt(g, st)).collect(),
            },
        StmtKind::Global(names) => NodeKind::Global(names.clone()),
        StmtKind::With { expr, name, body } => NodeKind::With {
            expr: lower_expr(g, expr),
            name: name.clone(),
            body: block(g, body),
        },
        StmtKind::Return(e) => NodeKind::Return(lower_expr(g, e)),
        StmtKind::Assign { name, mutable, value } => NodeKind::Assign {
            name: name.clone(),
            mutable: *mutable,
            value: lower_expr(g, value),
        },
        StmtKind::Match { subject, arms } => {
            let mut arm_ids = Vec::new();
            for (pat, guard, body) in arms {
                let p = lower_expr(g, pat);
                let gd = guard.as_ref().map(|e| lower_expr(g, e));
                let b = block(g, body);
                arm_ids.push(g.intern(
                    NodeKind::MatchArm { pat: p, guard: gd, body: b },
                    s.span.line,
                ));
            }
            NodeKind::Match {
                subject: lower_expr(g, subject),
                arms: arm_ids,
            }
        }
        StmtKind::If { arms, else_ } => {
            let mut arm_ids = Vec::new();
            for (cond, body) in arms {
                let c = lower_expr(g, cond);
                let b = block(g, body);
                arm_ids.push(g.intern(NodeKind::Arm { cond: c, body: b }, s.span.line));
            }
            NodeKind::If {
                arms: arm_ids,
                else_: else_.as_ref().map(|b| block(g, b)).unwrap_or_default(),
            }
        }
        StmtKind::IndexAssign { target, index, value } => NodeKind::IndexAssign {
            target: lower_expr(g, target),
            index: lower_expr(g, index),
            value: lower_expr(g, value),
        },
        StmtKind::While { cond, body, else_ } => NodeKind::While {
            cond: lower_expr(g, cond),
            body: block(g, body),
            else_: else_.as_ref().map(|b| block(g, b)).unwrap_or_default(),
        },
        StmtKind::For { vars, iter, body, else_ } => NodeKind::For {
            vars: vars.clone(),
            iter: lower_expr(g, iter),
            body: block(g, body),
            else_: else_.as_ref().map(|b| block(g, b)).unwrap_or_default(),
        },
        StmtKind::Unpack { names, value } => NodeKind::Unpack {
            names: names.clone(),
            value: lower_expr(g, value),
        },
        StmtKind::MultiAssign { names, mutable, value } => NodeKind::MultiAssign {
            names: names.clone(),
            mutable: *mutable,
            value: lower_expr(g, value),
        },
        StmtKind::Seq { body } => NodeKind::Seq { body: block(g, body) },
        StmtKind::Assert { cond, msg } => NodeKind::Assert {
            cond: lower_expr(g, cond),
            msg: msg.as_ref().map(|m| lower_expr(g, m)),
        },
        StmtKind::Expr(e) => NodeKind::ExprStmt(lower_expr(g, e)),
        StmtKind::Break => NodeKind::Break,
        StmtKind::Continue => NodeKind::Continue,
        StmtKind::Pass => NodeKind::Pass,
        StmtKind::Try { body, excepts, finally_ } => {
            let mut xps = Vec::new();
            for c in excepts {
                let ty = c.ty.as_ref().map(|e| lower_expr(g, e));
                let b = block(g, &c.body);
                xps.push(g.intern(
                    NodeKind::Xcp { ty, name: c.name.clone(), body: b },
                    s.span.line,
                ));
            }
            NodeKind::Try {
                body: block(g, body),
                excepts: xps,
                finally_: finally_.as_ref().map(|b| block(g, b)).unwrap_or_default(),
            }
        }
        StmtKind::Raise(e) => NodeKind::Raise(lower_expr(g, e)),
        StmtKind::Yield(e) => NodeKind::Yield(lower_expr(g, e)),
        StmtKind::Class { name, base, decorators, body } => NodeKind::Class {
            name: name.clone(),
            base: base.as_ref().map(|b| lower_expr(g, b)),
            decorators: decorators.iter().map(|d| lower_expr(g, d)).collect(),
            body: body.iter().map(|s| lower_stmt(g, s)).collect(),
        },
        StmtKind::AttrAssign { obj, name, value } => NodeKind::AttrAssign {
            obj: lower_expr(g, obj),
            name: name.clone(),
            value: lower_expr(g, value),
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
        StmtKind::Requires { body } => NodeKind::Requires(block(g, body)),
        StmtKind::Ensures { body } => NodeKind::Ensures(block(g, body)),
        StmtKind::State { body } => NodeKind::State(block(g, body)),
    };
    g.intern(kind, line)
}

fn block(g: &mut Graph, stmts: &[Stmt]) -> Vec<NodeId> {
    stmts.iter().map(|s| lower_stmt(g, s)).collect()
}

fn lower_expr(g: &mut Graph, e: &Expr) -> NodeId {
    if let ExprKind::Try(inner) = &e.kind {
        // `e?` — propagation de none (retour anticipé de la fonction)
        let id = lower_expr(g, inner);
        return g.intern(NodeKind::Propagate(id), e.span.line);
    }
    let line = e.span.line;
    let kind = match &e.kind {
        ExprKind::Int(v) => NodeKind::Int(*v),
        ExprKind::Float(v) => NodeKind::Float(v.to_bits()),
        ExprKind::Str(s) => NodeKind::Str(s.clone()),
        ExprKind::Bool(b) => NodeKind::Bool(*b),
        ExprKind::NoneLit => NodeKind::NoneLit,
        ExprKind::Ident(n) => NodeKind::Ident(n.clone()),
        ExprKind::Call { func, args } => NodeKind::Call {
            func: lower_expr(g, func),
            args: args.iter().map(|a| lower_expr(g, a)).collect(),
        },
        ExprKind::Binary { op, lhs, rhs } => NodeKind::Binary {
            op: binop_code(*op),
            lhs: lower_expr(g, lhs),
            rhs: lower_expr(g, rhs),
        },
        ExprKind::Unary { op, operand } => NodeKind::Unary {
            op: unop_code(*op),
            operand: lower_expr(g, operand),
        },
        ExprKind::List(items) => {
            NodeKind::List(items.iter().map(|i| lower_expr(g, i)).collect())
        }
        ExprKind::DictLit(pairs) => NodeKind::Dict(
            pairs
                .iter()
                .map(|(k, v)| (lower_expr(g, k), lower_expr(g, v)))
                .collect(),
        ),
        ExprKind::Index { obj, index } => NodeKind::Index {
            obj: lower_expr(g, obj),
            index: lower_expr(g, index),
        },
        ExprKind::Slice { obj, lo, hi, step } => NodeKind::Slice {
            obj: lower_expr(g, obj),
            lo: lo.as_ref().map(|e| lower_expr(g, e)),
            hi: hi.as_ref().map(|e| lower_expr(g, e)),
            step: step.as_ref().map(|e| lower_expr(g, e)),
        },
        ExprKind::FStr(parts) => NodeKind::FStr(
            parts
                .iter()
                .map(|p| match p {
                    juv_syntax::FPart::Lit(s) => {
                        g.intern(NodeKind::Str(s.clone()), e.span.line)
                    }
                    juv_syntax::FPart::Expr(x) => lower_expr(g, x),
                })
                .collect(),
        ),
        ExprKind::ListComp { expr, vars, iter, cond } => NodeKind::LComp {
            expr: lower_expr(g, expr),
            vars: vars.clone(),
            iter: lower_expr(g, iter),
            cond: cond.as_ref().map(|c| lower_expr(g, c)),
        },
        ExprKind::SetLit(items) => NodeKind::Set(
            items.iter().map(|e| lower_expr(g, e)).collect(),
        ),
        ExprKind::SetComp { expr, vars, iter, cond } => NodeKind::SComp {
            expr: lower_expr(g, expr),
            vars: vars.clone(),
            iter: lower_expr(g, iter),
            cond: cond.as_ref().map(|c| lower_expr(g, c)),
        },
        ExprKind::DictComp { k, v, vars, iter, cond } => NodeKind::DComp {
            k: lower_expr(g, k),
            v: lower_expr(g, v),
            vars: vars.clone(),
            iter: lower_expr(g, iter),
            cond: cond.as_ref().map(|c| lower_expr(g, c)),
        },
        ExprKind::Ternary { cond, then, else_ } => NodeKind::Ternary {
            cond: lower_expr(g, cond),
            then: lower_expr(g, then),
            else_: lower_expr(g, else_),
        },
        ExprKind::CmpChain { first, ops } => NodeKind::CmpChain {
            first: lower_expr(g, first),
            ops: ops
                .iter()
                .map(|(op, e)| (*op as u8, lower_expr(g, e)))
                .collect(),
        },
        ExprKind::Lambda { params, body } => NodeKind::Lambda {
            params: params.clone(),
            body: lower_expr(g, body),
        },
        ExprKind::Attr { obj, name } => NodeKind::Attr {
            obj: lower_expr(g, obj),
            name: name.clone(),
        },
        ExprKind::MethodCall { obj, name, args } => NodeKind::MethodCall {
            obj: lower_expr(g, obj),
            name: name.clone(),
            args: args.iter().map(|a| lower_expr(g, a)).collect(),
        },
        ExprKind::Spread(e) => NodeKind::Spread(lower_expr(g, e)),
        ExprKind::Kwarg { name, value } => NodeKind::Kwarg {
            name: name.clone(),
            value: lower_expr(g, value),
        },
        ExprKind::KwSpread(e) => NodeKind::KwSpread(lower_expr(g, e)),
        ExprKind::Try(_) => unreachable!(),
    };
    g.intern(kind, line)
}

fn binop_code(op: BinOp) -> u8 {
    op as u8
}

fn unop_code(op: UnOp) -> u8 {
    op as u8
}
