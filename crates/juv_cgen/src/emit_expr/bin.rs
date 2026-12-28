//! `Binary` expressions → C. `/` always produces Float (Juv
//! int/int → float semantics); `**` requires a float operand
//! (`pow`); `%`/`//` flottants via `fmod`/`floor`.
//! Comparaisons → Bool (0/1).

use super::expr;
use crate::emit_stmt::Ctx;
use crate::ty::{is_num, join, Ty};
use juv_gsp::NodeId;

/// `(code, Ty)` — `None` = hors périmètre.
pub(crate) fn bin(
    ctx: &Ctx,
    op: u8,
    lhs: NodeId,
    rhs: NodeId,
) -> Option<(String, Ty)> {
    let (l, lt) = expr(ctx, lhs)?;
    let (r, rt) = expr(ctx, rhs)?;
    // `x in s` / `x not in s` on set/dict (before the numeric
    // guard — the container is not numeric).
    if op == 15 || op == 18 {
        return crate::emit_dict::bin_in(&l, lt, &r, rt, op == 18);
    }
    // `s == t` / `s != t` on `char*`: strcmp (content
    // comparison, not pointers).
    if lt == Ty::CStr || rt == Ty::CStr {
        if lt != Ty::CStr || rt != Ty::CStr {
            return None;
        }
        return match op {
            // `s + t` → concat persistante arena (juv_scat) ;
            // opérandes castées (littéral "x" = char*).
            0 => Some((
                format!("juv_scat((int64_t)({l}),(int64_t)({r}))"),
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
    match op {
        0 | 1 | 2 => b(
            format!("({l} {} {r})", ["+", "-", "*"][op as usize]),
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
        // % → modulo plancher Python (signe du diviseur), pas
        // le `%` C (signe du dividende) : identité divmod.
        4 => b(
            if f {
                format!("juv_fmodd({l}, {r})")
            } else {
                format!("juv_fmod({l}, {r})")
            },
            if f { Ty::Float } else { Ty::Int },
        ),
        13 if f => b(format!("pow({l}, {r})"), Ty::Float),
        5..=10 => b(
            format!(
                "({l} {} {r})",
                ["==", "!=", "<", ">", "<=", ">="][(op - 5) as usize]
            ),
            Ty::Bool,
        ),
        11 | 12 => b(
            format!("({l} {} {r})", if op == 11 { "&&" } else { "||" }),
            Ty::Bool,
        ),
        _ => None, // 13 int, in/is/not-in
    }
}
