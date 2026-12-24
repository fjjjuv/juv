//! `n_tensor`/`n_mul`/`n_add`/`n_sum` — tenseurs 1-D float en
//! natif (buffers `[err|len|cap|data…]` de doubles via
//! `juv_nalloc`). Int fill produit des Ints en Juv → refusé
//! (le programme reste interprété, comportement identique).

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;
use juv_gsp::NodeKind;

/// `(code, Ty)` — `None` si hors du sous-ensemble tenseur.
pub(crate) fn tensor(
    ctx: &Ctx,
    n: &str,
    args: &[NodeId],
) -> Option<(String, Ty)> {
    // `n_tensor([d], v)` — literal 1-D dims + Float fill.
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
    None
}
