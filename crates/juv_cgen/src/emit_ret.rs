//! `return` of collection literals → `juv_rb` static buffer
//! (`[err|len|cap|data]` — interleaved pairs for dicts).
//! The buffer is unique per call: only one compiled fn is alive
//! at a time (no nested native call on this channel).

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// `return [e0, e1, ..]` — numeric elements, no spread,
/// `juv_rb` cap 4096. Writes `[err|len|cap|data]` then returns the ptr.
pub(crate) fn ret_list(
    ctx: &mut Ctx,
    items: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    if items.len() > 4096 {
        return None;
    }
    let mut es = Vec::with_capacity(items.len());
    let mut et: Option<Ty> = None;
    for i in items {
        let (s, t) = expr(ctx, *i)?;
        if !crate::ty::is_num(t) && t != Ty::CStr {
            return None; // spread/others → refusal
        }
        et = Some(match et {
            None => t,
            Some(a) => crate::ty::join(a, t),
        });
        es.push((s, t));
    }
    // Homogeneous list only: a CStr among nums = refusal.
    if es.iter().any(|(_, t)| *t == Ty::CStr) && et != Some(Ty::CStr) {
        return None;
    }
    // `list<str>` literal: the literals'/statics' `char*` are
    // valid during decoding (copy on the Juv side before cstrs drop).
    let rt = match et.unwrap_or(Ty::Int) {
        Ty::Float => Ty::ListF,
        Ty::Bool => Ty::ListB,
        Ty::CStr => Ty::ListS,
        _ => Ty::ListI,
    };
    match ctx.ret {
        None => ctx.ret = Some(rt),
        Some(r) if r == rt => {}
        _ => return None,
    }
    pad2(w, ind);
    *w += &format!("juv_rb[0]=0;juv_rb[1]={0};juv_rb[2]={0};\n", items.len());
    for (k, (s, t)) in es.iter().enumerate() {
        pad2(w, ind);
        let v = match (rt, t) {
            (Ty::ListF, Ty::Float) => format!("juv_d2i({s})"),
            (Ty::ListF, _) => format!("juv_d2i(juv_i2d({s}))"),
            _ => s.clone(),
        };
        *w += &format!("juv_rb[{}]={v};\n", k + 3);
    }
    // `ensures:` on list-return: `result` = buffer ptr.
    if !ctx.ens.is_empty() {
        pad2(w, ind);
        *w += "int64_t result = (int64_t)juv_rb;\n";
        ctx.vars.insert("result".into(), rt);
        for e in ctx.ens.clone() {
            let (es, _) = expr(ctx, e)?;
            pad2(w, ind);
            *w += &format!("if(!({es})){{juv_err=4;return 0;}}\n");
        }
    }
    pad2(w, ind);
    *w += "return (int64_t)juv_rb;\n";
    Some(())
}

pub(crate) fn pad2(w: &mut String, n: usize) {
    w.push_str(&"  ".repeat(n));
}
