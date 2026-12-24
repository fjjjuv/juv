//! Expressions → C (numeric subset v1). Each node yields
//! `(code, Ty)`; `None` = out of scope → the fn stays interpreted.
//!
//! `/` always produces Float (Juv int/int → float semantics);
//! `**` requires a float operand (`pow`, precision); `%`/`//`
//! flottants via `fmod`/`floor`. Comparaisons → Bool (0/1).

mod bin;
mod dlit;

use crate::emit_idx::c_escape;
use crate::emit_stmt::Ctx;
use crate::ty::{is_num, join, Ty};
use juv_gsp::{NodeId, NodeKind};

pub(crate) fn expr(
    ctx: &Ctx,
    id: NodeId,
) -> Option<(String, Ty)> {
    use NodeKind::*;
    let g = ctx.g;
    match g.kind(id) {
        Int(v) => Some((format!("{v}LL"), Ty::Int)),
        // `v` = u64 bits of the f64 (graph Eq+Hash) → C literal.
        Float(v) => {
            Some((format!("{:?}", f64::from_bits(*v)), Ty::Float))
        }
        Bool(b) => Some((if *b { "1".into() } else { "0".into() }, Ty::Bool)),
        Ident(n) => ctx.vars.get(n).map(|t| {
            ctx.reads.borrow_mut().insert(n.clone());
            (n.clone(), *t)
        }),
        // Str literal → C `const char*` (UTF-8, octal for
        // controls); internal NUL refused (marshal requires it too).
        Str(s) if !s.contains('\0') => {
            Some((format!("\"{}\"", c_escape(s)), Ty::CStr))
        }
        Unary { op, operand } => {
            let (s, t) = expr(ctx, *operand)?;
            if !is_num(t) {
                return None;
            }
            match op {
                // -x : Int → `j_neg` (i64::MIN overflow, no
                // wrap); Float → `(-f)`; Bool REFUSED (interp parity).
                0 if t == Ty::Int => {
                    Some((format!("j_neg({s})"), Ty::Int))
                }
                0 if t == Ty::Float => {
                    Some((format!("(-{s})"), Ty::Float))
                }
                0 => None,
                // not x → Bool
                1 => Some((format!("(!{s})"), Ty::Bool)),
                _ => None,
            }
        }
        Binary { op, lhs, rhs } => bin::bin(ctx, *op, *lhs, *rhs),
        Dict(pairs) => dlit::dlit(ctx, pairs),
        Ternary { cond, then, else_ } => {
            let (c, _) = expr(ctx, *cond)?;
            let (t, tt) = expr(ctx, *then)?;
            let (e, et) = expr(ctx, *else_)?;
            if !is_num(tt) || !is_num(et) {
                return None;
            }
            Some((format!("({c} ? {t} : {e})"), join(tt, et)))
        }
        // `xs[i]`/`d[k]` — `[err|len|cap|data]` buffer (bounded) or
        // dict pairs; out-of-bounds/missing key → `err=1`.
        Index { obj, index } => {
            crate::emit_idx::index(ctx, *obj, *index)
        }
        Call { func, args } => crate::emit_call::call(ctx, *func, args),
        _ => None, // Str, List lit., FStr, CmpChain, Slice…
    }
}
