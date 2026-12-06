//! `for v in it` → boucle for C : `range(..)` (bornes int) ou
//! `for x in xs` sur `list<int>`/`list<float>` (lecture seule v0).

use crate::emit_expr::expr;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::{elem, Ty};
use juv_gsp::{NodeId, NodeKind};

/// Dispatch selon la forme de l'itérable. `vars` = cibles du `for`
/// (1 = élément/clé ; 2 = paire `k,v` — dicts seulement).
pub(crate) fn for_loop(
    ctx: &mut Ctx,
    vars: &[String],
    iter: NodeId,
    body: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    use NodeKind::*;
    match ctx.g.kind(iter) {
        Call { .. } if vars.len() == 1 => {
            for_range(ctx, &vars[0], iter, body, w, ind)
        }
        Ident(n) => match ctx.vars.get(n) {
            Some(t) if elem(*t).is_some() && vars.len() == 1 => {
                for_list(ctx, &vars[0], n, body, w, ind)
            }
            Some(t) if crate::ty::dkv(*t).is_some() => {
                crate::emit_dict::for_dict(ctx, vars, n, body, w, ind)
            }
            _ => None,
        },
        _ => None,
    }
}

/// `for x in xs` — `x` reçoit l'élément (ty connu du buffer).
fn for_list(
    ctx: &mut Ctx,
    v: &str,
    xs: &str,
    body: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let et = elem(*ctx.vars.get(xs)?)?;
    let pad = "  ".repeat(ind);
    let (len, load) = match et {
        Ty::Int => (
            format!("((int64_t*)({xs}))[1]"),
            format!("((int64_t*)({xs}))[3+__i_{v}]"),
        ),
        Ty::Float => (
            format!("((int64_t*)({xs}))[1]"),
            format!("((double*)(({xs})+3))[__i_{v}]"),
        ),
        Ty::Bool => (
            format!("((int64_t*)({xs}))[1]"),
            format!("((int64_t*)({xs}))[3+__i_{v}]"),
        ),
        // `list<str>` : slots i64 portant des `char*`.
        Ty::CStr => (
            format!("((int64_t*)({xs}))[1]"),
            format!(
                "((int64_t)((char**)((int64_t*)({xs})+3))[__i_{v}])"
            ),
        ),
        _ => return None,
    };
    *w += &format!(
        "{pad}for (int64_t __i_{v} = 0; __i_{v} < {len}; __i_{v}++) {{\n{pad}  {v} = {load};\n"
    );
    for s in body {
        stmts(ctx, *s, w, ind + 1)?;
    }
    *w += &format!("{pad}}}\n");
    Some(())
}

/// `for v in range(lo, hi, step)` — pas négatif géré à l'exécution.
fn for_range(
    ctx: &mut Ctx,
    v: &str,
    iter: NodeId,
    body: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    use NodeKind::*;
    let Call { func, args } = ctx.g.kind(iter) else {
        return None;
    };
    if !matches!(ctx.g.kind(*func), Ident(n) if n == "range")
        || args.len() > 3
    {
        return None;
    }
    let e = |ctx: &Ctx, i: usize, d: &str| {
        args.get(i)
            .map(|a| expr(ctx, *a))
            .unwrap_or_else(|| Some((d.into(), Ty::Int)))
    };
    let (a0, a1, a2) = (e(ctx, 0, "0")?, e(ctx, 1, "0")?, e(ctx, 2, "1")?);
    if a0.1 != Ty::Int || a1.1 != Ty::Int || a2.1 != Ty::Int {
        return None;
    }
    let (lo, hi) = if args.len() >= 2 {
        (a0.0, a1.0)
    } else {
        ("0".into(), a0.0)
    };
    let step = a2.0;
    w.push_str(&"  ".repeat(ind));
    *w += &format!("{v} = {lo};\n");
    w.push_str(&"  ".repeat(ind));
    // `__p` positif → `v < hi`, négatif → `v > hi` (sémantique range).
    *w += &format!(
        "for (int64_t __p_{v} = {step}; __p_{v} != 0 && \
         (__p_{v} > 0 ? {v} < {hi} : {v} > {hi}); {v} += __p_{v}) {{\n"
    );
    for s in body {
        stmts(ctx, *s, w, ind + 1)?;
    }
    w.push_str(&"  ".repeat(ind));
    *w += "}\n";
    Some(())
}
