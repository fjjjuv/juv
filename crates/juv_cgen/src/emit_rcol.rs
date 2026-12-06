//! `return` de littéraux dict/set → `juv_rb` (paires entrelacées
//! pour dict : `[err|len|cap | k0,v0,…]`, cap en paires).

use crate::emit_expr::expr;
use crate::emit_ret::pad2;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// `return {k: v, …}` — dict littéral homogène : clés int/`char*`,
/// valeurs int/float → buffer paires `[err|len|cap | k0,v0,…]`
/// (cap en paires) ; ≤2048 paires.
pub(crate) fn ret_dict(
    ctx: &mut Ctx,
    items: &[(NodeId, NodeId)],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    if items.len() > 2048 {
        return None;
    }
    let mut ks: Option<Ty> = None;
    let mut vs: Option<Ty> = None;
    let mut es = Vec::with_capacity(items.len());
    for (kn, vn) in items {
        let (kc, kt) = expr(ctx, *kn)?;
        let (vc, vt) = expr(ctx, *vn)?;
        if kt != Ty::Int && kt != Ty::CStr {
            return None; // float/bool interdits en clé (RtKey)
        }
        if !matches!(vt, Ty::Int | Ty::Float | Ty::CStr | Ty::Bool) {
            return None;
        }
        ks = Some(match ks {
            None => kt,
            Some(a) if a == kt => a,
            _ => return None,
        });
        vs = Some(match vs {
            None => vt,
            // `join` seulement pour les valeurs numériques —
            // str/bool exigent l'homogénéité stricte.
            Some(a) if matches!(a, Ty::Int | Ty::Float | Ty::Bool)
                && matches!(vt, Ty::Int | Ty::Float | Ty::Bool) =>
            {
                crate::ty::join(a, vt)
            }
            Some(a) if a == vt => a,
            _ => return None,
        });
        es.push((kc, kt, vc, vt));
    }
    let (kf, vf) = (ks?, vs?);
    if !matches!(vf, Ty::Int | Ty::Float | Ty::CStr | Ty::Bool) {
        return None;
    }
    let rt = match (kf, vf) {
        (Ty::Int, Ty::Int) => Ty::DII,
        (Ty::Int, Ty::Float) => Ty::DIF,
        (Ty::Int, Ty::CStr) => Ty::DIS,
        (Ty::Int, Ty::Bool) => Ty::DIB,
        (Ty::CStr, Ty::Int) => Ty::DSI,
        (Ty::CStr, Ty::Float) => Ty::DSF,
        (Ty::CStr, Ty::CStr) => Ty::DSS,
        (Ty::CStr, Ty::Bool) => Ty::DSB,
        _ => return None,
    };
    match ctx.ret {
        None => ctx.ret = Some(rt),
        Some(r) if r == rt => {}
        _ => return None,
    }
    pad2(w, ind);
    *w += &format!("juv_rb[0]=0;juv_rb[1]={0};juv_rb[2]={0};\n", items.len());
    for (j, (kc, kt, vc, vt)) in es.iter().enumerate() {
        pad2(w, ind);
        let k = if *kt == Ty::CStr {
            format!("(int64_t)({kc})")
        } else {
            kc.clone()
        };
        let v = match (vf, vt) {
            (Ty::Float, Ty::Float) => format!("juv_d2i({vc})"),
            (Ty::Float, _) => format!("juv_d2i(juv_i2d({vc}))"),
            (Ty::CStr, _) => format!("(int64_t)({vc})"),
            _ => vc.clone(),
        };
        *w += &format!("juv_rb[{}]={k};juv_rb[{}]={v};\n", 3 + 2 * j, 4 + 2 * j);
    }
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

/// `return {e, …}` — set littéral homogène int/`char*` → buffer
/// `[err|len|cap|data]` (≤4096).
pub(crate) fn ret_set(
    ctx: &mut Ctx,
    items: &[NodeId],
    w: &mut String,
    ind: usize,
) -> Option<()> {
    if items.len() > 4096 {
        return None;
    }
    let mut et: Option<Ty> = None;
    let mut es = Vec::with_capacity(items.len());
    for i in items {
        let (s, t) = expr(ctx, *i)?;
        if t != Ty::Int && t != Ty::CStr {
            return None; // float interdit (RtKey) ; bool : v1
        }
        et = Some(match et {
            None => t,
            Some(a) if a == t => a,
            _ => return None,
        });
        es.push((s, t));
    }
    let rt = if et? == Ty::CStr { Ty::SetS } else { Ty::SetI };
    match ctx.ret {
        None => ctx.ret = Some(rt),
        Some(r) if r == rt => {}
        _ => return None,
    }
    pad2(w, ind);
    *w += &format!("juv_rb[0]=0;juv_rb[1]={0};juv_rb[2]={0};\n", items.len());
    for (j, (s, t)) in es.iter().enumerate() {
        pad2(w, ind);
        let v = if *t == Ty::CStr {
            format!("(int64_t)({s})")
        } else {
            s.clone()
        };
        *w += &format!("juv_rb[{}]={v};\n", j + 3);
    }
    pad2(w, ind);
    *w += "return (int64_t)juv_rb;\n";
    Some(())
}
