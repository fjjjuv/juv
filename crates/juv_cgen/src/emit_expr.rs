//! Expressions → C (sous-ensemble numérique v1). Chaque nœud rend
//! `(code, Ty)` ; `None` = hors périmètre → la fn reste interprétée.
//!
//! `/` produit toujours Float (sémantique Juv int/int → float) ;
//! `**` exige un opérande float (`pow`, précision) ; `%`/`//`
//! flottants via `fmod`/`floor`. Comparaisons → Bool (0/1).

use crate::emit_stmt::Ctx;
use crate::ty::{is_num, join, num, Ty};
use juv_gsp::{NodeId, NodeKind};

/// Chaîne Juv → corps de littéral C (UTF-8 brut ; `\"` `\\` `\n`
/// `\r` `\t`, autres contrôles en octal `\ooo`).
pub(crate) fn c_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\r' => out += "\\r",
            '\t' => out += "\\t",
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out += &format!("\\{:03o}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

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
        Ident(n) => ctx.vars.get(n).map(|t| (n.clone(), *t)),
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
        // `xs[i]` — buffer `[err|len|cap|data]` : lecture bornée,
        // hors-limites → `err=1` (l'appelant Juv lève l'erreur FR).
        Index { obj, index } => {
            let (o, ot) = expr(ctx, *obj)?;
            let (i, it) = expr(ctx, *index)?;
            if it != Ty::Int {
                return None;
            }
            // index négatif = depuis la fin (sémantique Juv/Python)
            let j = format!("(({i})<0?((int64_t*)({o}))[1]+({i}):({i}))");
            let ok = |v: &str| {
                format!("(({j})>=0&&({j})<((int64_t*)({o}))[1]?{v}:(((int64_t*)({o}))[0]=1,0))")
            };
            match ot {
                Ty::ListI => Some((ok(&format!("((int64_t*)({o}))[3+({j})]")), Ty::Int)),
                Ty::ListF => Some((
                    ok(&format!("((double*)(({o})+3))[{j}]")),
                    Ty::Float,
                )),
                Ty::ListB => Some((ok(&format!("((int64_t*)({o}))[3+({j})]")), Ty::Bool)),
                Ty::ListS => Some((
                    ok(&format!(
                        "((int64_t)((char**)((int64_t*)({o})+3))[{j}])"
                    )),
                    Ty::CStr,
                )),
                _ => None, // str/dict/slice → interprété
            }
        }
        Call { func, args } => crate::emit_call::call(ctx, *func, args),
        _ => None, // Str, List lit., FStr, CmpChain, Slice…
    }
}
