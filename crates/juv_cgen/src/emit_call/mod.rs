//! `f(args)` calls in the compiled subset: `len(xs)` on
//! a list buffer, builtins `str`/`int`/`float`, tenseurs `n_*`
//! (see `tensor`), else a cross fn of the `ctx.sigs` set (same
//! crystallization pass) with arg conversion to target kinds.

mod conv;
mod tensor;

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
    // `print(x)` unary on a known type → C helper; returns 0
    // (comma-expr — assignable without breaking compilation).
    if n == "print" && args.len() == 1 {
        let (s, t) = expr(ctx, args[0])?;
        // arg bound ONCE then `juv_err` tested: a failed call
        // doesn't print a corrupted value (interp parity).
        let (v, f) = match t {
            Ty::Int => ("int64_t", "juv_pint"),
            Ty::Bool => ("int64_t", "juv_pbool"),
            Ty::Float => ("double", "juv_pflt"),
            Ty::CStr => ("int64_t", "juv_pstr"),
            _ => return None,
        };
        let arg = if t == Ty::CStr { "(char*)__v" } else { "__v" };
        let init = if t == Ty::CStr {
            format!("(int64_t)({s})")
        } else {
            s
        };
        return Some((
            format!("({{{v} __v={init};juv_err?0LL:({f}({arg}),0LL);}})"),
            Ty::Int,
        ));
    }
    // Tenseurs 1-D float (`n_tensor`/`n_mul`/`n_add`/`n_sum`).
    if let Some(r) = tensor::tensor(ctx, n, args) {
        return Some(r);
    }
    // Conversions `str`/`int`/`float` (subset strict).
    if let Some(r) = conv::conv(ctx, n, args) {
        return Some(r);
    }
    // `len(xs)` → `[err|len|cap|data]` header (len = slot 1);
    // `len(s)` on `char*` → strlen.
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
    // Each arg converted to the target param kind (i64 bits).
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
    // Arity >8: `f(int64_t* a)` — C99 compound literal.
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
