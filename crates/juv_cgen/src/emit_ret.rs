//! `return` de littéraux collections → buffer statique `juv_rb`
//! (`[err|len|cap|data]` — paires entrelacées pour les dicts).
//! Le buffer est unique par appel : une seule fn compilée vit à
//! la fois (pas d'appel natif imbriqué sur ce canal).

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// `return [e0, e1, ..]` — éléments numériques, pas de spread,
/// cap `juv_rb` 4096. Écrit `[err|len|cap|data]` puis rend le ptr.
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
            return None; // spread/autres → refus
        }
        et = Some(match et {
            None => t,
            Some(a) => crate::ty::join(a, t),
        });
        es.push((s, t));
    }
    // Liste homogène seulement : un CStr parmi des num = refus.
    if es.iter().any(|(_, t)| *t == Ty::CStr) && et != Some(Ty::CStr) {
        return None;
    }
    // `list<str>` littéral : les `char*` des littéraux/statiques sont
    // valides pendant le décodage (copy côté Juv avant drop cstrs).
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
    // `ensures:` sur retour-liste : `result` = ptr du buffer.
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
