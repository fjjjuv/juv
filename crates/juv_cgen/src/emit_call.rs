//! Appels `f(args)` dans le sous-ensemble compilé : `len(xs)` sur
//! buffer liste, sinon fn croisée du set `ctx.sigs` (même passe de
//! cristallisation) avec conversion d'args vers les kinds cibles.

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeKind::{self, *};

/// `Call { func, args }` → `(code, Ty)` ; `None` = non compilable.
pub(crate) fn call(
    ctx: &Ctx,
    func: juv_gsp::NodeId,
    args: &[juv_gsp::NodeId],
) -> Option<(String, Ty)> {
    let Ident(n) = ctx.g.kind(func) else {
        return None;
    };
    // `print(x)` unaire sur type connu → helper C ; retourne 0
    // (comma-expr — assignable sans casser la compilation).
    if n == "print" && args.len() == 1 {
        let (s, t) = expr(ctx, args[0])?;
        // arg lié UNE fois puis `juv_err` testé : un appel en
        // erreur n'imprime pas de valeur corrompue (parité interp).
        let (v, f) = match t {
            Ty::Int => ("int64_t", "juv_pint"),
            Ty::Bool => ("int64_t", "juv_pbool"),
            Ty::Float => ("double", "juv_pflt"),
            Ty::CStr => ("int64_t", "juv_pstr"),
            _ => return None,
        };
        let arg = if t == Ty::CStr { "(char*)__v" } else { "__v" };
        return Some((
            format!("({{{v} __v={s};juv_err?0LL:({f}({arg}),0LL);}})"),
            Ty::Int,
        ));
    }
    // `n_tensor([d], v)` — dims littéral 1-D + fill Float → buffer
    // f64 alloué. Fill Int produit des Ints en Juv → refus (le
    // programme reste interprété, comportement strictement égal).
    if n == "n_tensor" && args.len() == 2 {
        let NodeKind::List(dims) = ctx.g.kind(args[0]) else {
            return None;
        };
        if dims.len() != 1 {
            return None; // 1-D seulement en natif
        }
        let NodeKind::Int(d) = ctx.g.kind(dims[0]) else {
            return None; // dims non constantes → interprété
        };
        let (fs, ft) = expr(ctx, args[1])?;
        if ft != Ty::Float {
            return None;
        }
        return Some((format!("juv_nt1({d}, {fs})"), Ty::ListF));
    }
    // `n_mul`/`n_add` : list<float>×list<float> ou broadcast
    // scalaire — `n_sum` : réduction f64.
    if (n == "n_mul" || n == "n_add") && args.len() == 2 {
        let (as_, at) = expr(ctx, args[0])?;
        let (bs, bt) = expr(ctx, args[1])?;
        if at != Ty::ListF {
            return None;
        }
        let s = match bt {
            Ty::ListF => {
                let f = if n == "n_mul" { "juv_nmul" } else { "juv_nadd" };
                return Some((format!("{f}({as_}, {bs})"), Ty::ListF));
            }
            Ty::Float => bs,
            Ty::Int => format!("(double)({bs})"),
            _ => return None,
        };
        let m = if n == "n_mul" { 1 } else { 0 };
        return Some((format!("juv_nmuls({as_}, {s}, {m})"), Ty::ListF));
    }
    if n == "n_sum" && args.len() == 1 {
        let (as_, at) = expr(ctx, args[0])?;
        if at != Ty::ListF {
            return None;
        }
        return Some((format!("juv_nsum({as_})"), Ty::Float));
    }
    // `len(xs)` → en-tête `[err|len|cap|data]` (len = slot 1) ;
    // `len(s)` sur `char*` → strlen.
    if n == "len" {
        if let [a] = args {
            let (o, ot) = expr(ctx, *a)?;
            match ot {
                t if crate::ty::dkv(t).is_some()
                    || matches!(
                        t,
                        Ty::ListI | Ty::ListF | Ty::ListB | Ty::ListS
                            | Ty::SetI | Ty::SetS
                    ) =>
                {
                    return Some((
                        format!("(((int64_t*)({o}))[1])"),
                        Ty::Int,
                    ));
                }
                Ty::CStr => {
                    return Some((
                        format!("(juv_ulen((char*)({o})))"),
                        Ty::Int,
                    ));
                }
                _ => {}
            }
        }
        return None;
    }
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
            (Ty::CStr, Ty::CStr) => format!("(int64_t){s}"),
            (Ty::ListI, Ty::ListI) | (Ty::ListF, Ty::ListF)
            | (Ty::ListB, Ty::ListB) | (Ty::ListS, Ty::ListS)
            | (Ty::SetI, Ty::SetI) | (Ty::SetS, Ty::SetS)
            | (Ty::DII, Ty::DII) | (Ty::DIF, Ty::DIF)
            | (Ty::DIS, Ty::DIS) | (Ty::DIB, Ty::DIB)
            | (Ty::DSI, Ty::DSI) | (Ty::DSF, Ty::DSF)
            | (Ty::DSS, Ty::DSS) | (Ty::DSB, Ty::DSB) => s,
            _ => return None,
        });
    }
    // Arité >8 : `f(int64_t* a)` — compound literal C99.
    let c = if ptys.len() > 8 {
        format!("{}((int64_t[]){{{}}})", crate::c_name(n), as_.join(", "))
    } else {
        format!("{}({})", crate::c_name(n), as_.join(", "))
    };
    Some((
        if *ret == Ty::Float {
            format!("juv_i2d({c})")
        } else {
            c
        },
        *ret,
    ))
}
