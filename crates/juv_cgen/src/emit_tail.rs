//! Statements in RETURN POSITION (implicit Juv return: the
//! last stmt's value = the fn's value — `ExprStmt(e)`
//! ≡ `return e`; `If`/`Seq` propagate the tail to their last).
//! Any other node delegates to `stmts` (the upstream `ends_return`
//! guarantees we only get here with a valued tail).

use crate::emit_expr::expr;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::Ty;
use juv_gsp::{NodeId, NodeKind};

pub(crate) fn stmts_tail(
    ctx: &mut Ctx,
    id: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    match ctx.g.kind(id) {
        // Retour implicite — `n * n` terminal ≡ `return n * n`.
        NodeKind::ExprStmt(e) => ret_val(ctx, *e, w, ind),
        NodeKind::If { arms, else_ } => {
            for (i, a) in arms.iter().enumerate() {
                let NodeKind::Arm { cond, body } = ctx.g.kind(*a) else {
                    return None;
                };
                let kw = if i == 0 { "if" } else { "} else if" };
                let c = crate::emit_expr::expr(ctx, *cond)?.0;
                *w += &format!("{}{} ({}) {{\n", "  ".repeat(ind), kw, c);
                stmts_last(ctx, body, w, ind + 1)?;
            }
            *w += &"  ".repeat(ind);
            *w += if else_.is_empty() { "}\n" } else { "} else {\n" };
            stmts_last(ctx, else_, w, ind + 1)?;
            if !else_.is_empty() {
                *w += &"  ".repeat(ind);
                *w += "}\n";
            }
            Some(())
        }
        NodeKind::Seq { body } => stmts_last(ctx, body, w, ind),
        _ => stmts(ctx, id, w, ind), // Return & others — unchanged
    }
}

/// Sequence in tail: the last stmt carries the return value,
/// the others emit normally.
fn stmts_last(
    ctx: &mut Ctx,
    body: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let Some((last, head)) = body.split_last() else { return Some(()) };
    for s in head {
        stmts(ctx, *s, w, ind)?;
    }
    stmts_tail(ctx, *last, w, ind)
}

/// `return <e>` (or `ExprStmt` in tail = implicit return):
/// literals → static buffer, else type checks + `ensures`.
pub(crate) fn ret_val(
    ctx: &mut Ctx,
    e: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    use NodeKind::*;
    match ctx.g.kind(e) {
        List(items) => {
            return crate::emit_ret::ret_list(ctx, items, w, ind);
        }
        Dict(items) => {
            return crate::emit_rcol::ret_dict(ctx, items, w, ind);
        }
        Set(items) => {
            return crate::emit_rcol::ret_set(ctx, items, w, ind);
        }
        SComp { expr, vars, iter, cond } => {
            return crate::emit_rcomp::ret_scomp(
                ctx, *expr, vars, *iter, *cond, w, ind,
            );
        }
        _ => {}
    }
    let (s, t) = expr(ctx, e)?;
    if !crate::ty::is_num(t)
        && crate::ty::elem(t).is_none()
        && crate::ty::dkv(t).is_none()
        && t != Ty::CStr
    {
        return None;
    }
    match ctx.ret {
        None => ctx.ret = Some(t),
        Some(r) if r == t => {}
_ => return None, // mixed return types → refusal
    }
    w.push_str(&"  ".repeat(ind));
    // `ensures:`: `result` bound (return type), `juv_err=4`
    // if a contract fails — checked on the Juv side post-call.
    if !ctx.ens.is_empty() {
        let (ct, vs) = if t == Ty::Float {
            ("double", s.clone())
        } else {
            ("int64_t", format!("(int64_t)({s})"))
        };
        *w += &format!("{{ {ct} result = {vs};\n");
        ctx.vars.insert("result".into(), t);
        for e in ctx.ens.clone() {
            let (es, _) = expr(ctx, e)?;
            w.push_str(&"  ".repeat(ind + 1));
            *w += &format!("if(!({es})){{juv_err=4;return 0;}}\n");
        }
        w.push_str(&"  ".repeat(ind));
        *w += "}\n";
        w.push_str(&"  ".repeat(ind));
    }
    if t == Ty::Float {
        *w += &format!("return juv_d2i({s});\n");
    } else if t == Ty::CStr {
        *w += &format!("return (int64_t){s};\n"); // `char*`
    } else {
        *w += &format!("return {s};\n"); // liste : `s` = ptr
    }
    Some(())
}
