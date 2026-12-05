//! Expressions → C (sous-ensemble numérique v1). Chaque nœud rend
//! `(code, Ty)` ; `None` = hors périmètre → la fn reste interprétée.
//!
//! `/` produit toujours Float (sémantique Juv int/int → float) ;
//! `**` exige un opérande float (`pow`, précision) ; `%`/`//`
//! flottants via `fmod`/`floor`. Comparaisons → Bool (0/1).

use crate::emit_stmt::Ctx;
use crate::ty::{join, num, Ty};
use juv_gsp::{NodeId, NodeKind};

pub(crate) fn expr(
    ctx: &Ctx,
    id: NodeId,
) -> Option<(String, Ty)> {
    use NodeKind::*;
    let g = ctx.g;
    match g.kind(id) {
        Int(v) => Some((format!("{v}LL"), Ty::Int)),
        Float(v) => Some((format!("{v}"), Ty::Float)),
        Bool(b) => Some((if *b { "1".into() } else { "0".into() }, Ty::Bool)),
        Ident(n) => ctx.vars.get(n).map(|t| (n.clone(), *t)),
        Unary { op, operand } => {
            let (s, t) = expr(ctx, *operand)?;
            match op {
                // -x : Bool promu Int (`-True` = -1, Python)
                0 => Some((format!("(-{s})"), num(t))),
                // not x → Bool
                1 => Some((format!("(!{s})"), Ty::Bool)),
                _ => None,
            }
        }
        Binary { op, lhs, rhs } => {
            let (l, lt) = expr(ctx, *lhs)?;
            let (r, rt) = expr(ctx, *rhs)?;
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
            Some((format!("({c} ? {t} : {e})"), join(tt, et)))
        }
        Call { func, args } => {
            let Ident(n) = g.kind(*func) else {
                return None;
            };
            let (ptys, ret) = ctx.sigs.get(n)?;
            if ptys.len() != args.len() {
                return None;
            }
            // Chaque arg converti au kind du paramètre cible (bits i64).
            let mut as_ = Vec::with_capacity(args.len());
            for (a, pt) in args.iter().zip(ptys) {
                let (s, t) = expr(ctx, *a)?;
                as_.push(match (t, pt) {
                    (Ty::Int, Ty::Int)
                    | (Ty::Bool, Ty::Bool)
                    | (Ty::Bool, Ty::Int) => s,
                    (Ty::Int, Ty::Float) | (Ty::Bool, Ty::Float) => {
                        format!("juv_d2i((double)({s}))")
                    }
                    (Ty::Float, Ty::Float) => format!("juv_d2i({s})"),
                    _ => return None, // Float→Int, Int→Bool : refusé
                });
            }
            let call = format!("{}({})", crate::c_name(n), as_.join(", "));
            Some((
                if *ret == Ty::Float {
                    format!("juv_i2d({call})")
                } else {
                    call
                },
                *ret,
            ))
        }
        _ => None, // Str, List, Index, FStr, CmpChain…
    }
}
