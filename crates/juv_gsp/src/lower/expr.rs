//! `lower_expr` — AST expressions → interned GSP nodes (split from lower.rs).
use super::{binop_code, unop_code};
use crate::{Graph, Loc, NodeId, NodeKind};
use juv_syntax::{Expr, ExprKind};

pub(crate) fn lower_expr(g: &mut Graph, e: &Expr, file: u32) -> NodeId {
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

