//! Builtin conversions `str(x)`/`int(x)`/`float(x)` → C.
//! Sémantique stricte : `str(Float)` refusé (format %.17g
//! trimmed non répliqué) ; `int("…")`/`float("…")` refusés —
//! `strtoll`/`strtod` avalent un préfixe où Juv lève une
//! erreur → parité interpréteur d'abord.

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// `(code, Ty)` — `None` si conversion hors périmètre.
pub(crate) fn conv(
    ctx: &Ctx,
    n: &str,
    args: &[NodeId],
) -> Option<(String, Ty)> {
    if args.len() != 1 {
        return None;
    }
    let (s, t) = expr(ctx, args[0])?;
    Some(match n {
        "str" => match t {
            Ty::Int => (format!("juv_i2s({s})"), Ty::CStr),
            Ty::Bool => (format!("(int64_t)juv_b2s({s})"), Ty::CStr),
            Ty::CStr => (s, Ty::CStr),
            _ => return None,
        },
        "int" => match t {
            Ty::Int | Ty::Bool => (s, Ty::Int),
            Ty::Float => (format!("(int64_t)({s})"), Ty::Int),
            _ => return None,
        },
        "float" => match t {
            Ty::Float => (s, Ty::Float),
            Ty::Int | Ty::Bool => (format!("(double)({s})"), Ty::Float),
            _ => return None,
        },
        _ => return None,
    })
}
