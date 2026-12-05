//! `for v in range(..)` → boucle for C. Bornes int requises.

use crate::emit_expr::expr;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::Ty;
use juv_gsp::{NodeId, NodeKind};

/// `for v in range(lo, hi, step)` — pas négatif géré à l'exécution.
pub(crate) fn for_range(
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
