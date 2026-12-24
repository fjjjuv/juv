//! String-builder vars — `t = t + s` en boucle ne doit pas
//! fuiter O(n²) mémoire via `juv_scat`/arena (200k iters ≈
//! 20 Go → OOM → segfault). Une var devient « builder » (buffer
//! malloc `[cap|len|data]` réalloué ×2, append en place) ssi :
//! typée `CStr`, ≥1 self-concat, JAMAIS aliasée (assignée à une
//! autre var, stockée dans une collection, passée à une fn
//! utilisateur, retournée, yield, capturée par une lambda/closure)
//! et JAMAIS liée hors `Assign` (for/unpack/with/except/global).
//! Tout escape → chemin `juv_scat` classique — sémantique
//! d'immutabilité strictement préservée.

use crate::emit_esc::{bound_elsewhere, escapes, has_selfcat};
use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

/// `Assign{name, value}` — émission builder :
/// `t = t + s` → `juv_sapp` (append in-place) ; autre valeur
/// `CStr` → `juv_srst` (reset du même buffer — un malloc par var).
pub(crate) fn assign(
    ctx: &Ctx,
    name: &str,
    value: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    if let NodeKind::Binary { op: 0, lhs, rhs } = ctx.g.kind(value) {
        if matches!(ctx.g.kind(*lhs), NodeKind::Ident(n) if n == name) {
            // `t = t + str(e)` — formatage direct dans le buffer.
            if let NodeKind::Call { func, args } = ctx.g.kind(*rhs) {
                let one = args.len() == 1;
                let is_str = matches!(ctx.g.kind(*func), NodeKind::Ident(f) if f == "str");
                if one && is_str {
                    if let Some((es, Ty::Int)) = expr(ctx, args[0]) {
                        *w += &"  ".repeat(ind);
                        *w += &format!("{name} = juv_sappi({name},{es});\n");
                        return Some(());
                    }
                }
            }
            let (rs, rt) = expr(ctx, *rhs)?;
            if rt == Ty::CStr {
                *w += &"  ".repeat(ind);
                *w += &format!("{name} = juv_sapp({name},(int64_t)({rs}));\n");
                return Some(());
            }
        }
    }
    let (s, t) = expr(ctx, value)?;
    if t != Ty::CStr {
        return None;
    }
    *w += &"  ".repeat(ind);
    *w += &format!("{name} = juv_srst({name},(int64_t)({s}));\n");
    Some(())
}

/// Vars éligibles builder (en-tête) — `vars` inclut les params
/// (`Ty::CStr`) : le prologue les convertit via `juv_srst(0, _p)`
/// (cf. emit.rs), ils sont donc éligibles eux aussi.
pub(crate) fn builder_vars(
    g: &Graph,
    stmts: &[NodeId],
    vars: &BTreeMap<String, Ty>,
) -> BTreeSet<String> {
    let mut bound = BTreeSet::new();
    for &s in stmts {
        bound_elsewhere(g, s, &mut bound);
    }
    vars.iter()
        .filter(|(n, t)| {
            **t == Ty::CStr
                && !bound.contains(*n)
                && stmts.iter().any(|&s| has_selfcat(g, s, n))
                && !stmts.iter().any(|&s| escapes(g, s, n, false))
        })
        .map(|(n, _)| n.clone())
        .collect()
}
