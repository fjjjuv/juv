//! Expressions → C (sous-ensemble numérique v1). Chaque nœud rend
//! `(code, Ty)` ; `None` = hors périmètre → la fn reste interprétée.
//!
//! `/` produit toujours Float (sémantique Juv int/int → float) ;
//! `**` exige un opérande float (`pow`, précision) ; `%`/`//`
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
        // `v` = bits u64 du f64 (Eq+Hash du graphe) → littéral C.
        Float(v) => {
            Some((format!("{:?}", f64::from_bits(*v)), Ty::Float))
        }
        Bool(b) => Some((if *b { "1".into() } else { "0".into() }, Ty::Bool)),
        Ident(n) => ctx.vars.get(n).map(|t| {
            ctx.reads.borrow_mut().insert(n.clone());
            (n.clone(), *t)
        }),
        // Littéral str → `const char*` C (UTF-8, octal pour les
        // contrôles) ; NUL interne refusé (marshal l'exige aussi).
        Str(s) if !s.contains('\0') => {
            Some((format!("\"{}\"", c_escape(s)), Ty::CStr))
        }
        Unary { op, operand } => {
            let (s, t) = expr(ctx, *operand)?;
            if !is_num(t) {
                return None;
            }
            match op {
                // -x : Int → `j_neg` (débordement i64::MIN, pas de
                // wrap) ; Float → `(-f)` ; Bool REFUSÉ (parité interp).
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
            // `x in s` / `x not in s` sur set/dict (avant le garde
            // numérique — le conteneur n'est pas numérique).
            if *op == 15 || *op == 18 {
                return crate::emit_dict::bin_in(&l, lt, &r, rt, *op == 18);
            }
            // `s == t` / `s != t` sur `char*` : strcmp (comparaison
            // de contenu, pas de pointeurs).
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
                return None; // listes/autres : pas d'ops en C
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
        // `xs[i]`/`d[k]` — buffer `[err|len|cap|data]` (borné) ou
        // paires dict ; hors-limites/clé absente → `err=1`.
        Index { obj, index } => {
            crate::emit_idx::index(ctx, *obj, *index)
        }
        Call { func, args } => crate::emit_call::call(ctx, *func, args),
        _ => None, // Str, List lit., FStr, CmpChain, Slice…
    }
}
