//! Statements → C (sous-ensemble v0). `None` = hors périmètre.

use crate::emit_expr::expr;
use juv_gsp::{Graph, NodeId, NodeKind};

fn pad(w: &mut String, n: usize) {
    w.push_str(&"  ".repeat(n));
}

pub(crate) fn stmts(
    w: &mut String,
    g: &Graph,
    id: NodeId,
    ind: usize,
    known: &dyn Fn(&str) -> bool,
) -> Option<()> {
    use NodeKind::*;
    match g.kind(id) {
        Return(e) => {
            pad(w, ind);
            *w += &format!("return {};\n", expr(g, *e, known)?);
        }
        Assign { name, value, .. } => {
            pad(w, ind);
            *w += &format!("{name} = {};\n", expr(g, *value, known)?);
        }
        ExprStmt(e) => {
            pad(w, ind);
            *w += &format!("{};\n", expr(g, *e, known)?);
        }
        If { arms, else_ } => {
            for (i, a) in arms.iter().enumerate() {
                let Arm { cond, body } = g.kind(*a) else {
                    return None;
                };
                pad(w, ind);
                let kw = if i == 0 { "if" } else { "} else if" };
                *w += &format!("{kw} ({}) {{\n", expr(g, *cond, known)?);
                for s in body {
                    stmts(w, g, *s, ind + 1, known)?;
                }
            }
            pad(w, ind);
            if else_.is_empty() {
                *w += "}\n";
            } else {
                *w += "} else {\n";
                for s in else_ {
                    stmts(w, g, *s, ind + 1, known)?;
                }
                pad(w, ind);
                *w += "}\n";
            }
        }
        While { cond, body, else_ } if else_.is_empty() => {
            pad(w, ind);
            *w += &format!("while ({}) {{\n", expr(g, *cond, known)?);
            for s in body {
                stmts(w, g, *s, ind + 1, known)?;
            }
            pad(w, ind);
            *w += "}\n";
        }
        For { vars, iter, body, else_ }
            if vars.len() == 1 && else_.is_empty() =>
        {
            for_range(w, g, &vars[0], *iter, body, ind, known)?;
        }
        Seq { body } => {
            for s in body {
                stmts(w, g, *s, ind, known)?;
            }
        }
        Break => {
            pad(w, ind);
            *w += "break;\n";
        }
        Continue => {
            pad(w, ind);
            *w += "continue;\n";
        }
        Pass => {}
        _ => return None, // assert, try, match, class… → interprété
    }
    Some(())
}

/// `for v in range(lo, hi, step)` — pas négatif géré à l'exécution.
fn for_range(
    w: &mut String,
    g: &Graph,
    v: &str,
    iter: NodeId,
    body: &[NodeId],
    ind: usize,
    known: &dyn Fn(&str) -> bool,
) -> Option<()> {
    use NodeKind::*;
    let Call { func, args } = g.kind(iter) else {
        return None;
    };
    if !matches!(g.kind(*func), Ident(n) if n == "range") || args.len() > 3 {
        return None;
    }
    let e = |i: usize, d: &str| {
        args.get(i)
            .map(|a| expr(g, *a, known))
            .unwrap_or_else(|| Some(d.into()))
    };
    let (lo, hi) = if args.len() >= 2 {
        (e(0, "0")?, e(1, "0")?)
    } else {
        ("0".into(), e(0, "0")?)
    };
    let step = e(2, "1")?;
    pad(w, ind);
    *w += &format!("{v} = {lo};\n");
    pad(w, ind);
    // `__p` positif → `v < hi`, négatif → `v > hi` (sémantique range).
    *w += &format!(
        "for (int64_t __p_{v} = {step}; __p_{v} != 0 && \
         (__p_{v} > 0 ? {v} < {hi} : {v} > {hi}); {v} += __p_{v}) {{\n"
    );
    for s in body {
        stmts(w, g, *s, ind + 1, known)?;
    }
    pad(w, ind);
    *w += "}\n";
    Some(())
}
