//! `return {e for x in it if c}` — set comprehension → `juv_rb`
//! `[err|len|cap|data]` (cap 4096; overflow → err=1, error
//! on the decode side — never a truncated result).

use crate::emit_expr::expr;
use crate::emit_ret::pad2;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;
use juv_gsp::NodeKind::*;

/// Emission of `return` of a set comprehension: iterates `iter`
/// (range or already-typed collection), filters by `cond`, fills
/// `juv_rb`. `None` = unsupported shape → fn interpreted.
pub(crate) fn ret_scomp(
    ctx: &mut Ctx,
    e: NodeId,
    vars: &[String],
    iter: NodeId,
    cond: Option<NodeId>,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    if vars.len() != 1 {
        return None;
    }
    let v = vars[0].as_str();
    let et = *ctx.vars.get(v)?; // the `collect_vars` pre-pass set it
    let (it_s, it_t) = expr(ctx, e)?; // item — type → SetI ou SetS
    let rt = match it_t {
        Ty::Int => Ty::SetI,
        Ty::CStr => Ty::SetS,
        _ => return None,
    };
    match ctx.ret {
        None => ctx.ret = Some(rt),
        Some(r) if r == rt => {}
        _ => return None,
    }
    pad2(w, ind);
    *w += "juv_rb[0]=0;juv_rb[1]=0;juv_rb[2]=4096;\n";
    // Iteration loop — body = guard + bounded fill.
    let item = match it_t {
        Ty::CStr => format!("(int64_t)({it_s})"),
        _ => it_s,
    };
    let push = format!(
        "if(juv_rb[1]>=4096){{juv_rb[0]=1;return (int64_t)juv_rb;}}\n  juv_rb[3+juv_rb[1]++]={item};"
    );
    let body = if let Some(c) = cond {
        let (cs, ct) = expr(ctx, c)?;
        if ct != Ty::Bool && ct != Ty::Int {
            return None;
        }
        format!("if({cs}){{ {push} }}")
    } else {
        push
    };
    iter_emit(ctx, v, et, iter, &body, w, ind)?;
    pad2(w, ind);
    *w += "return (int64_t)juv_rb;\n";
    Some(())
}

/// La boucle de `ret_scomp` : `for v in iter` — range(i64),
/// list/set (i64 slots) or dict (keys — 2-by-2 pairs).
fn iter_emit(
    ctx: &mut Ctx,
    v: &str,
    et: Ty,
    iter: NodeId,
    body: &str,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let pad = "  ".repeat(ind);
    match ctx.g.kind(iter) {
        Call { func, args }
            if matches!(ctx.g.kind(*func), Ident(n) if n == "range")
                && args.len() <= 3 =>
        {
            let e = |i: usize, d: &str| {
                args.get(i)
                    .map(|a| expr(ctx, *a))
                    .unwrap_or_else(|| Some((d.into(), Ty::Int)))
            };
            let (a0, a1, a2) = (e(0, "0")?, e(1, "0")?, e(2, "1")?);
            if a0.1 != Ty::Int || a1.1 != Ty::Int || a2.1 != Ty::Int {
                return None;
            }
            let (lo, hi) = if args.len() >= 2 {
                (a0.0, a1.0)
            } else {
                ("0".into(), a0.0)
            };
            *w += &format!(
                "{pad}{v} = {lo};\n{pad}for (int64_t __q_{v} = {0}; __q_{v} != 0 && \
                 (__q_{v} > 0 ? {v} < {1} : {v} > {1}); {v} += __q_{v}) {{\n{pad}  {body}\n{pad}}}\n",
                a2.0, hi, v = v, pad = pad, body = body
            );
            Some(())
        }
        Ident(n) => {
            let t = *ctx.vars.get(n)?;
            let (len, stride, base) = if crate::ty::dkv(t).is_some() {
                (format!("((int64_t*)({n}))[1]"), 2, 3)
            } else if crate::ty::elem(t).is_some() {
                (format!("((int64_t*)({n}))[1]"), 1, 3)
            } else {
                return None;
            };
            let load = format!("((int64_t*)({n}))[{base}+{stride}*__c_{v}]");
            let assign = match et {
                Ty::Float => format!("{v} = juv_i2d({load});"),
                _ => format!("{v} = {load};"),
            };
            *w += &format!(
                "{pad}for (int64_t __c_{v} = 0; __c_{v} < {len}; __c_{v}++) {{\n{pad}  {assign}\n{pad}  {body}\n{pad}}}\n"
            );
            Some(())
        }
        _ => None,
    }
}
