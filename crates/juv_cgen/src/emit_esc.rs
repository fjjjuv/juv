//! Analyse d'échappement des vars string-builder (emit_build) :
//! `bound_elsewhere` = noms liés hors `Assign` ; `has_selfcat` =
//! `t = t + s` présent ; `escapes` = `Ident(t)` atteint une
//! position « store » (sa valeur survit à l'évaluation → alias).

use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeSet;

/// Noms liés par autre chose qu'`Assign` — leur écriture ne
/// passe pas par `emit_build::assign` → jamais builders.
pub(crate) fn bound_elsewhere(
    g: &Graph,
    id: NodeId,
    out: &mut BTreeSet<String>,
) {
    use NodeKind::*;
    match g.kind(id) {
        For { vars, iter, body, else_ } => {
            out.extend(vars.iter().cloned());
            bound_elsewhere(g, *iter, out);
            for s in body.iter().chain(else_) {
                bound_elsewhere(g, *s, out);
            }
        }
        Unpack { names, value } | MultiAssign { names, value, .. } => {
            out.extend(names.iter().cloned());
            bound_elsewhere(g, *value, out);
        }
        With { expr, name, body } => {
            if let Some(n) = name {
                out.insert(n.clone());
            }
            bound_elsewhere(g, *expr, out);
            for s in body {
                bound_elsewhere(g, *s, out);
            }
        }
        Xcp { ty, name, body } => {
            if let Some(n) = name {
                out.insert(n.clone());
            }
            if let Some(t) = ty {
                bound_elsewhere(g, *t, out);
            }
            for s in body {
                bound_elsewhere(g, *s, out);
            }
        }
        Global(names) => {
            out.extend(names.iter().cloned());
        }
        Nonlocal(names) => {
            out.extend(names.iter().cloned());
        }
        _ => {
            juv_gsp::children::map_children(g.kind(id), &mut |c| {
                bound_elsewhere(g, c, out);
                c
            });
        }
    }
}

/// `t = t + s` (`t += s` désucré pareil) quelque part ?
pub(crate) fn has_selfcat(g: &Graph, id: NodeId, t: &str) -> bool {
    if let NodeKind::Assign { name, value, .. } = g.kind(id) {
        if name == t && is_selfadd(g, *value, t) {
            return true;
        }
    }
    let mut found = false;
    juv_gsp::children::map_children(g.kind(id), &mut |c| {
        found |= has_selfcat(g, c, t);
        c
    });
    found
}

fn is_selfadd(g: &Graph, id: NodeId, t: &str) -> bool {
    matches!(g.kind(id), NodeKind::Binary { op: 0, lhs, .. }
        if matches!(g.kind(*lhs), NodeKind::Ident(n) if n == t))
}

/// Builtins qui consomment une string sans retenir le pointeur.
fn consume_call(g: &Graph, func: NodeId) -> bool {
    matches!(g.kind(func), NodeKind::Ident(f)
        if matches!(f.as_str(),
            "len" | "print" | "str" | "int" | "float" | "bool" | "repr"
            | "ord" | "chr" | "abs" | "type" | "input" | "round"
            | "min" | "max" | "sum" | "hash" | "range"))
}

/// `Ident(t)` en position « store » (valeur potentiellement
/// retenue au-delà de l'évaluation) ? `store` descend via les
/// nœuds transparents (Ternary propage le rôle de son parent).
pub(crate) fn escapes(g: &Graph, id: NodeId, t: &str, store: bool) -> bool {
    use NodeKind::*;
    let e = |i: NodeId, s: bool| escapes(g, i, t, s);
    match g.kind(id) {
        Ident(n) => store && n == t,
        Ternary { cond, then, else_ } => {
            e(*cond, false) || e(*then, store) || e(*else_, store)
        }
        Assign { value, .. } | MultiAssign { value, .. } | Unpack { value, .. }
        | Return(value) | Raise(value) | Yield(value) | Propagate(value)
        | Spread(value) | KwSpread(value) | Kwarg { value, .. } => e(*value, true),
        IndexAssign { target, index, value } => {
            e(*target, true) || e(*index, true) || e(*value, true)
        }
        AttrAssign { obj, value, .. } => e(*obj, true) || e(*value, true),
        Attr { obj, .. } => e(*obj, true),
        Call { func, args } => {
            e(*func, true)
                || args.iter().any(|&a| e(a, !consume_call(g, *func)))
        }
        MethodCall { obj, args, .. } => {
            e(*obj, false) || args.iter().any(|&a| e(a, true))
        }
        List(v) | Set(v) => v.iter().any(|&x| e(x, true)),
        Dict(ps) => ps.iter().any(|&(k, v)| e(k, true) || e(v, true)),
        SComp { expr, iter, cond, .. } | LComp { expr, iter, cond, .. } => {
            e(*expr, true) || e(*iter, false)
                || cond.is_some_and(|c| e(c, false))
        }
        DComp { k, v, iter, cond, .. } => {
            e(*k, true) || e(*v, true) || e(*iter, false)
                || cond.is_some_and(|c| e(c, false))
        }
        Lambda { body, .. } => e(*body, true),
        FnDef { body, .. } => body.iter().any(|&s| e(s, true)),
        MatchArm { pat, guard, body } => {
            e(*pat, true)
                || guard.is_some_and(|c| e(c, false))
                || body.iter().any(|&s| e(s, false))
        }
        _ => {
            let mut f = false;
            juv_gsp::children::map_children(g.kind(id), &mut |c| {
                f |= escapes(g, c, t, false);
                c
            });
            f
        }
    }
}
