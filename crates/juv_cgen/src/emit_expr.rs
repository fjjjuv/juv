//! Expressions → C (numeric subset v1). Each node yields
//! `(code, Ty)`; `None` = out of scope → the fn stays interpreted.
//!
//! `/` always produces Float (Juv int/int → float semantics);
//! `**` requires a float operand (`pow`, precision); `%`/`//`
//! flottants via `fmod`/`floor`. Comparaisons → Bool (0/1).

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
        Binary { op, lhs, rhs } => {
            let (l, lt) = expr(ctx, *lhs)?;
            let (r, rt) = expr(ctx, *rhs)?;
            // `x in s` / `x not in s` on set/dict (before the numeric
            // guard — the container is not numeric).
            if *op == 15 || *op == 18 {
                return crate::emit_dict::bin_in(&l, lt, &r, rt, *op == 18);
            }
            // `s == t` / `s != t` on `char*`: strcmp (content
            // comparison, not pointers).
            if lt == Ty::CStr || rt == Ty::CStr {
                if lt != Ty::CStr || rt != Ty::CStr {
                    return None;
                }
                return match *op {
                    // `s + t` → concat via buffer statique juv_sb.
                    0 => Some((
                        format!("juv_scat({l},{r})"),
                        Ty::CStr,
                    )),
                    5 => Some((
                        format!("(strcmp((char*)({l}),(char*)({r}))==0)"),
                        Ty::Bool,
                    )),
                    6 => Some((
                        format!("(strcmp((char*)({l}),(char*)({r}))!=0)"),
                        Ty::Bool,
                    )),
                    _ => None,
                };
            }
            if !is_num(lt) || !is_num(rt) {
                return None; // lists/others: no ops in C
            }
            let f = lt == Ty::Float || rt == Ty::Float;
            let b = |s, t| Some((s, t));
            match *op {
                0 | 1 | 2 => b(
                    format!("({l} {} {r})", ["+", "-", "*"][*op as usize]),
                    join(lt, rt),
                ),
                // / → Float ; // → fdiv int / floor float
                3 => b(
                    if f {
                        format!("({l} / {r})")
                    } else {
                        format!("((double){l} / {r})")
                    },
                    Ty::Float,
                ),
                14 => b(
                    if f {
                        format!("floor({l} / {r})")
                    } else {
                        format!("juv_fdiv({l}, {r})")
                    },
                    if f { Ty::Float } else { Ty::Int },
                ),
                4 => b(
                    if f {
                        format!("fmod({l}, {r})")
                    } else {
                        format!("({l} % {r})")
                    },
                    if f { Ty::Float } else { Ty::Int },
                ),
                13 if f => b(format!("pow({l}, {r})"), Ty::Float),
                5..=10 => b(
                    format!(
                        "({l} {} {r})",
                        ["==", "!=", "<", ">", "<=", ">="][(*op - 5) as usize]
                    ),
                    Ty::Bool,
                ),
                11 | 12 => b(
                    format!("({l} {} {r})", if *op == 11 { "&&" } else { "||" }),
                    Ty::Bool,
                ),
                _ => None, // 13 int, in/is/not-in
            }
        }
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
