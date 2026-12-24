//! `Dict` literal `{k0:v0,…}` → allocated sorted-pairs buffer
//! `[err|len|cap | k0,v0,k1,v1,…]` via `juv_dput`/`juv_dputS`
//! (insertion triée — ordre source quelconque, doublon = last
//! wins par remplacement). Monomorphe : clés et valeurs d'un
//! seul Ty chacun — mixte ou vide `{}` → `None` (interprété).

use super::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// `(kty, vty)` → `Ty::D__` ; clés Int/CStr, valeurs
/// Int/Float/CStr/Bool (slots i64).
fn dty(kt: Ty, vt: Ty) -> Option<Ty> {
    Some(match (kt, vt) {
        (Ty::Int, Ty::Int) => Ty::DII,
        (Ty::Int, Ty::Float) => Ty::DIF,
        (Ty::Int, Ty::CStr) => Ty::DIS,
        (Ty::Int, Ty::Bool) => Ty::DIB,
        (Ty::CStr, Ty::Int) => Ty::DSI,
        (Ty::CStr, Ty::Float) => Ty::DSF,
        (Ty::CStr, Ty::CStr) => Ty::DSS,
        (Ty::CStr, Ty::Bool) => Ty::DSB,
        _ => return None,
    })
}

/// Valeur C stockée dans un slot i64 : Float → bits, CStr → ptr.
fn slot(s: String, t: Ty) -> String {
    match t {
        Ty::Float => format!("juv_d2i({s})"),
        Ty::CStr => format!("(int64_t)({s})"),
        _ => s,
    }
}

pub(crate) fn dlit(
    ctx: &Ctx,
    pairs: &[(NodeId, NodeId)],
) -> Option<(String, Ty)> {
    let (first_k, first_v) = pairs.first()?;
    let (ks0, kt) = expr(ctx, *first_k)?;
    let (vs0, vt) = expr(ctx, *first_v)?;
    let ty = dty(kt, vt)?;
    let put = if kt == Ty::CStr { "juv_dputS" } else { "juv_dput" };
    let key = |s: String| slot(s, kt);
    let mut w = format!(
        "({{int64_t*b=(int64_t*)juv_nalloc({});b[0]=0;b[1]=0;b[2]={};",
        2 * pairs.len(),
        pairs.len()
    );
    w += &format!(
        "{}(b,{},{});",
        put,
        key(ks0),
        slot(vs0, vt)
    );
    for (k, v) in &pairs[1..] {
        let (ks, kty) = expr(ctx, *k)?;
        let (vs, vty) = expr(ctx, *v)?;
        if kty != kt || vty != vt {
            return None;
        }
        w += &format!("{}(b,{},{});", put, key(ks), slot(vs, vt));
    }
    w += "(int64_t)b;})";
    Some((w, ty))
}
