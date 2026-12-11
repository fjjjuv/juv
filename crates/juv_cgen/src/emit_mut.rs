//! List mutation in native code — `[err|len|cap|data]` buffer:
//!   `xs[i] = v`  → bounded write (negative index = from the end)
//!   `xs.push(v)` → writes if `len < cap`, else `err=2`
//! Out-of-bounds → `err=1`; cap exceeded → `err=2` (retry on the Juv
//! side with an enlarged buffer, or a Juv error). Write-back after the call.

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::{NodeId, NodeKind::*};

/// `(data_slot, C_value)` for a write into `n` — converts
/// `int`→`double` for `list<float>`; `None` = incompatible types.
fn dst(n: &str, ix: &str, lt: Ty, vt: Ty, v: &str) -> Option<(String, String)> {
    match (lt, vt) {
        (Ty::ListI, Ty::Int) | (Ty::ListI, Ty::Bool) => Some((
            format!("((int64_t*)({n}))[3+({ix})]"),
            v.to_string(),
        )),
        (Ty::ListB, Ty::Bool) => Some((
            format!("((int64_t*)({n}))[3+({ix})]"),
            v.to_string(),
        )),
        (Ty::ListS, Ty::CStr) => Some((
            format!("((int64_t*)({n}))[3+({ix})]"),
            format!("(int64_t)({v})"),
        )),
        (Ty::ListF, Ty::Float) => Some((
            format!("((double*)(({n})+3))[{ix}]"),
            v.to_string(),
        )),
        (Ty::ListF, Ty::Int) | (Ty::ListF, Ty::Bool) => Some((
            format!("((double*)(({n})+3))[{ix}]"),
            format!("(double)({v})"),
        )),
        _ => None,
    }
}

/// `xs[i] = v` — `target` must be a list known to `ctx.vars`
/// (local lists aren't compiled yet); `d[k] = v`
/// on a known dict delegates to `emit_dict::dict_assign`.
pub(crate) fn index_assign(
    ctx: &mut Ctx,
    target: NodeId,
    index: NodeId,
    value: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let Ident(n) = ctx.g.kind(target) else { return None };
    let lt = *ctx.vars.get(n)?;
    // `p["field"] = v` on a foreign struct → layout slot (str:
    // refus v0 ; float → bit-pattern via `juv_d2i`).
    if let Ty::Struct(sn) = lt {
        let Str(f) = ctx.g.kind(index) else { return None };
        let fs = crate::structs::struct_fields(sn)?;
        let ix = fs.iter().position(|(nm, _)| nm == f)?;
        let ft = fs[ix].1;
        let (v, vt) = expr(ctx, value)?;
        let v = match (ft, vt) {
            (Ty::Float, Ty::Float) => format!("juv_d2i({v})"),
            (Ty::Float, Ty::Int) | (Ty::Float, Ty::Bool) => {
                format!("juv_d2i((double)({v}))")
            }
            (Ty::Int, Ty::Int) | (Ty::Int, Ty::Bool) => v,
            (Ty::Bool, Ty::Bool) => format!("({v})!=0"),
            // `char*` — pointer to literal/CStr param (alive
            // until write-back, before the `cstrs` drop).
            (Ty::CStr, Ty::CStr) => format!("(int64_t)({v})"),
            _ => return None,
        };
        *w += &format!(
            "{}((int64_t*)({n}))[{ix}] = {v};\n",
            "  ".repeat(ind)
        );
        return Some(());
    }
    if crate::ty::dkv(lt).is_some() {
        return crate::emit_dict::dict_assign(ctx, n, index, value, w, ind);
    }
    let (i, it) = expr(ctx, index)?;
    let (v, vt) = expr(ctx, value)?;
    if it != Ty::Int {
        return None;
    }
    let (d, v) = dst(n, "__ix", lt, vt, &v)?;
    let pad = "  ".repeat(ind);
    *w += &format!(
        "{pad}{{ int64_t __ix = ({i}) + (({i})<0 ? ((int64_t*)({n}))[1] : 0);\n\
         {pad}  if (__ix<0||__ix>=((int64_t*)({n}))[1]) {{ ((int64_t*)({n}))[0]=1; return 0; }}\n\
         {pad}  {d} = {v}; }}\n"
    );
    Some(())
}

/// `xs.push(v)` — increments `len` in place; cap exceeded → err=2.
pub(crate) fn push_stmt(
    ctx: &mut Ctx,
    xs: NodeId,
    value: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    let Ident(n) = ctx.g.kind(xs) else { return None };
    let lt = *ctx.vars.get(n)?;
    let (v, vt) = expr(ctx, value)?;
    // `data[len++]` — len incremented in the index position.
    let (d, v) = dst(n, &format!("((int64_t*)({n}))[1]++"), lt, vt, &v)?;
    let pad = "  ".repeat(ind);
    *w += &format!(
        "{pad}if (((int64_t*)({n}))[1]>=((int64_t*)({n}))[2]) {{ ((int64_t*)({n}))[0]=2; return 0; }}\n\
         {pad}{d} = {v};\n"
    );
    Some(())
}
