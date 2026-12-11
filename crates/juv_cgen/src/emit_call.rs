//! `f(args)` calls in the compiled subset: `len(xs)` on
//! a list buffer, else a cross fn of the `ctx.sigs` set (same
//! crystallization pass) with arg conversion to target kinds.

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
        return Some((
            format!("({{{v} __v={s};juv_err?0LL:({f}({arg}),0LL);}})"),
            Ty::Int,
        ));
    }
    // `n_tensor([d], v)` — literal 1-D dims + Float fill → allocated
    // f64 buffer. Int fill produces Ints in Juv → refused (the
    // program stays interpreted, strictly identical behavior).
    if n == "n_tensor" && args.len() == 2 {
        let NodeKind::List(dims) = ctx.g.kind(args[0]) else {
            return None;
        };
        if dims.len() != 1 {
            return None; // 1-D only in native
        }
        let NodeKind::Int(d) = ctx.g.kind(dims[0]) else {
            return None; // non-constant dims → interpreted
        };
        let (fs, ft) = expr(ctx, args[1])?;
        if ft != Ty::Float {
            return None;
        }
        return Some((format!("juv_nt1({d}, {fs})"), Ty::ListF));
    }
    // `n_mul`/`n_add`: list<float>×list<float> or scalar
    // broadcast — `n_sum`: f64 reduction.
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
