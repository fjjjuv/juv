//! Dicts/sets en code natif — ABI buffers i64 :
//!   set<T>  : `[err|len|cap|data]` (données triées — `BTreeSet`)
//!   dict    : `[err|len|cap | k0,v0,k1,v1,…]` paires entrelacées,
//!             triées par clé (`BTreeMap`) ; cap compte des PAIRES.
//! `d[k]` clé absente → `err=1` ; `d[k]=v` nouvelle clé à cap pleine
//! → `err=2` (retry côté Juv, buffer agrandi). Write-back dict après
//! l'appel (sets = lecture seule v0 — pas de write-back).
//! Helpers C (préambule) : `juv_dfind`/`juv_dfindS` (index de paire
//! ou -1), `juv_dget`/`juv_dgetS` (slot valeur ou err=1),
//! `juv_sin`/`juv_sinS` (appartenance).

use crate::emit_expr::expr;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::{dkv, Ty};
use juv_gsp::NodeId;

/// `d[k]` → code de lecture du slot valeur (err=1 si clé absente) ;
/// `o`/`i` = expressions C déjà émises, `kt`/`vt` = types clé/valeur.
fn dget(o: &str, i: &str, kt: Ty, vt: Ty) -> (String, Ty) {
    let f = if kt == Ty::CStr { "juv_dgetS" } else { "juv_dget" };
    let k = if kt == Ty::CStr { format!("(int64_t)({i})") } else { i.into() };
    let raw = format!("{f}((int64_t*)({o}),{k})");
    (
        if vt == Ty::Float { format!("juv_i2d({raw})") } else { raw },
        vt,
    )
}

/// `Index { obj, index }` sur dict — `None` si `ot`/`it` incompatibles.
pub(crate) fn dindex(o: &str, ot: Ty, i: &str, it: Ty) -> Option<(String, Ty)> {
    let (kt, vt) = dkv(ot)?;
    if it != kt && !(kt == Ty::Int && it == Ty::Bool) {
        return None;
    }
    Some(dget(o, i, kt, vt))
}

/// `x in s` / `k in d` (op 15) et `not in` (op 18) → `(code, Bool)`.
/// `r`/`rt` = conteneur (set ou dict), `l`/`lt` = élément/clé.
pub(crate) fn bin_in(l: &str, lt: Ty, r: &str, rt: Ty, neg: bool) -> Option<(String, Ty)> {
    let m = match rt {
        Ty::SetI if lt == Ty::Int || lt == Ty::Bool => {
            format!("juv_sin((int64_t*)({r}),{l})")
        }
        Ty::SetS if lt == Ty::CStr => {
            format!("juv_sinS((int64_t*)({r}),(int64_t)({l}))")
        }
        t => {
            let (kt, _) = dkv(t)?;
            if lt != kt && !(kt == Ty::Int && lt == Ty::Bool) {
                return None;
            }
            let f = if kt == Ty::CStr { "juv_dfindS" } else { "juv_dfind" };
            let k = if kt == Ty::CStr {
                format!("(int64_t)({l})")
            } else {
                l.into()
            };
            format!("({f}((int64_t*)({r}),{k})>=0)")
        }
    };
    Some((if neg { format!("(!{m})") } else { m }, Ty::Bool))
}

/// `d[k] = v` — `n` = var dict connue ; clé existante → val strand,
/// nouvelle → append paire si `len<cap`, sinon `err=2` + retour 0.
pub(crate) fn dict_assign(
    ctx: &mut Ctx,
    n: &str,
    index: NodeId,
    value: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let (kt, vt) = dkv(*ctx.vars.get(n)?)?;
    let (i, it) = expr(ctx, index)?;
    let (v, t) = expr(ctx, value)?;
    if it != kt && !(kt == Ty::Int && it == Ty::Bool) {
        return None;
    }
    let k = if kt == Ty::CStr { format!("(int64_t)({i})") } else { i };
    let vs = match (vt, t) {
        (Ty::Int, Ty::Int) | (Ty::Int, Ty::Bool) => v,
        (Ty::Float, Ty::Float) => format!("juv_d2i({v})"),
        (Ty::Float, Ty::Int) | (Ty::Float, Ty::Bool) => {
            format!("juv_d2i((double)({v}))")
        }
        (Ty::CStr, Ty::CStr) => format!("(int64_t)({v})"),
        (Ty::Bool, Ty::Bool) => format!("({v})!=0"),
        _ => return None,
    };
    let f = if kt == Ty::CStr { "juv_dfindS" } else { "juv_dfind" };
    let pad = "  ".repeat(ind);
    *w += &format!(
        "{pad}{{ int64_t* __d = (int64_t*)({n}); int64_t __di = {f}(__d,{k});\n\
         {pad}  if (__di<0) {{ if (__d[1]>=__d[2]) {{ __d[0]=2; return 0; }}\n\
         {pad}    __di=__d[1]++; __d[3+2*__di]={k}; }}\n\
         {pad}  __d[4+2*__di]={vs}; }}\n"
    );
    Some(())
}

/// `for k in d` / `for k,v in d` — itère les paires (ordre trié).
pub(crate) fn for_dict(
    ctx: &mut Ctx,
    vars: &[String],
    n: &str,
    body: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let (_, vt) = dkv(*ctx.vars.get(n)?)?;
    if vars.is_empty() || vars.len() > 2 {
        return None;
    }
    let (k, v) = (vars[0].as_str(), vars.get(1).map(|s| s.as_str()));
    let pad = "  ".repeat(ind);
    // Slots i64 en tout cas (une clé str est un `char*` dans un slot).
    let kload = format!("((int64_t*)({n}))[3+2*__i_{k}]");
    *w += &format!(
        "{pad}for (int64_t __i_{k} = 0; __i_{k} < ((int64_t*)({n}))[1]; __i_{k}++) {{\n{pad}  {k} = {kload};\n"
    );
    if let Some(v) = v {
        let raw = format!("((int64_t*)({n}))[4+2*__i_{k}]");
        let vload = if vt == Ty::Float {
            format!("juv_i2d({raw})")
        } else {
            raw
        };
        *w += &format!("{pad}  {v} = {vload};\n");
    }
    for s in body {
        stmts(ctx, *s, w, ind + 1)?;
    }
    *w += &format!("{pad}}}\n");
    Some(())
}
