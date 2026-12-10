//! Appels `f(args)` dans le sous-ensemble compilé : `len(xs)` sur
//! buffer liste, sinon fn croisée du set `ctx.sigs` (même passe de
//! cristallisation) avec conversion d'args vers les kinds cibles.

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeKind::*;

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
        let f = match t {
            Ty::Int => format!("juv_pint({s})"),
            Ty::Bool => format!("juv_pbool({s})"),
            Ty::Float => format!("juv_pflt({s})"),
            Ty::CStr => format!("juv_pstr((char*)({s}))"),
            _ => return None,
        };
        return Some((format!("({f}, 0LL)"), Ty::Int));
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
