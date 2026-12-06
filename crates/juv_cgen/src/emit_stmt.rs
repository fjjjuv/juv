//! Statements → C (sous-ensemble numérique v1). `None` = refus.
//! (Pré-passe de typage : `emit_vars::collect_vars`.)

use crate::emit::Sigs;
use crate::emit_expr::expr;
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeMap;

pub(crate) struct Ctx<'a> {
    pub g: &'a Graph,
    pub vars: BTreeMap<String, Ty>,
    pub sigs: &'a Sigs,
    pub ret: Option<Ty>,
    /// `ensures:` accumulés — émis au point de retour (`result` lié).
    pub ens: Vec<NodeId>,
}

fn pad(w: &mut String, n: usize) {
    w.push_str(&"  ".repeat(n));
}

/// Corps de `requires:`/`ensures:` = statements — déroule `ExprStmt`.
fn unexpr(g: &Graph, id: NodeId) -> NodeId {
    match g.kind(id) {
        NodeKind::ExprStmt(e) => *e,
        _ => id,
    }
}

/// `return [e0, e1, ..]` — éléments numériques, pas de spread,
/// cap `juv_rb` 4096. Écrit `[err|len|cap|data]` puis rend le ptr.
fn ret_list(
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
    pad(w, ind);
    *w += &format!("juv_rb[0]=0;juv_rb[1]={0};juv_rb[2]={0};\n", items.len());
    for (k, (s, t)) in es.iter().enumerate() {
        pad(w, ind);
        let v = match (rt, t) {
            (Ty::ListF, Ty::Float) => format!("juv_d2i({s})"),
            (Ty::ListF, _) => format!("juv_d2i(juv_i2d({s}))"),
            _ => s.clone(),
        };
        *w += &format!("juv_rb[{}]={v};\n", k + 3);
    }
    // `ensures:` sur retour-liste : `result` = ptr du buffer.
    if !ctx.ens.is_empty() {
        pad(w, ind);
        *w += "int64_t result = (int64_t)juv_rb;\n";
        ctx.vars.insert("result".into(), rt);
        for e in ctx.ens.clone() {
            let (es, _) = expr(ctx, e)?;
            pad(w, ind);
            *w += &format!("if(!({es})){{juv_err=4;return 0;}}\n");
        }
    }
    pad(w, ind);
    *w += "return (int64_t)juv_rb;\n";
    Some(())
}

pub(crate) fn stmts(
    ctx: &mut Ctx,
    id: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    use NodeKind::*;
    match ctx.g.kind(id) {
        // M6 — contrats en natif : `requires` = garde en tête
        // (`juv_err=3`), `ensures` accumulé → émis aux `return`
        // (`juv_err=4`). `state` = env persistant → non compilable.
        Requires(b) => {
            for e in b {
                let (s, _) = expr(ctx, unexpr(ctx.g, *e))?;
                pad(w, ind);
                *w += &format!("if(!({s})){{juv_err=3;return 0;}}\n");
            }
        }
        Ensures(b) => ctx
            .ens
            .extend(b.iter().map(|e| unexpr(ctx.g, *e))),
        State(_) => return None,
        Return(e) => {
            // `return [a, b, ..]` — littéral → buffer statique juv_rb.
            if let List(items) = ctx.g.kind(*e) {
                return ret_list(ctx, items, w, ind);
            }
            let (s, t) = expr(ctx, *e)?;
            if !crate::ty::is_num(t)
                && crate::ty::elem(t).is_none()
                && t != Ty::CStr
            {
                return None;
            }
            match ctx.ret {
                None => ctx.ret = Some(t),
                Some(r) if r == t => {}
                _ => return None, // types de retour mixtes → refus
            }
            pad(w, ind);
            // `ensures:` : `result` lié (type du retour), `juv_err=4`
            // si un contrat échoue — vérifié côté Juv post-appel.
            if !ctx.ens.is_empty() {
                let (ct, vs) = if t == Ty::Float {
                    ("double", s.clone())
                } else {
                    ("int64_t", format!("(int64_t)({s})"))
                };
                *w += &format!("{{ {ct} result = {vs};\n");
                ctx.vars.insert("result".into(), t);
                for e in ctx.ens.clone() {
                    let (es, _) = expr(ctx, e)?;
                    pad(w, ind + 1);
                    *w += &format!("if(!({es})){{juv_err=4;return 0;}}\n");
                }
                pad(w, ind);
                *w += "}\n";
                pad(w, ind);
            }
            if t == Ty::Float {
                *w += &format!("return juv_d2i({s});\n");
            } else if t == Ty::CStr {
                *w += &format!("return (int64_t){s};\n"); // `char*`
            } else {
                *w += &format!("return {s};\n"); // liste : `s` = ptr
            }
        }
        Assign { name, value, .. } => {
            let (s, t) = expr(ctx, *value)?;
            pad(w, ind);
            if t == Ty::CStr {
                *w += &format!("{name} = (int64_t){s};\n"); // char*
            } else {
                *w += &format!("{name} = {s};\n");
            }
        }
        ExprStmt(e) => {
            // `xs.push(v)` — écriture dans le buffer (MethodCall).
            if let MethodCall { obj, name, args } = ctx.g.kind(*e) {
                if name == "push" && args.len() == 1 {
                    return crate::emit_mut::push_stmt(ctx, *obj, args[0], w, ind);
                }
            }
            // `push(xs, v)` — forme desucrée (Call).
            if let Call { func, args } = ctx.g.kind(*e) {
                if let Ident(n) = ctx.g.kind(*func) {
                    if n == "push" && args.len() == 2 {
                        return crate::emit_mut::push_stmt(
                            ctx, args[0], args[1], w, ind,
                        );
                    }
                }
            }
            pad(w, ind);
            *w += &format!("{};\n", expr(ctx, *e)?.0);
        }
        IndexAssign { target, index, value } => {
            return crate::emit_mut::index_assign(ctx, *target, *index, *value, w, ind);
        }
        If { arms, else_ } => {
            for (i, a) in arms.iter().enumerate() {
                let Arm { cond, body } = ctx.g.kind(*a) else {
                    return None;
                };
                pad(w, ind);
                let kw = if i == 0 { "if" } else { "} else if" };
                *w += &format!("{kw} ({}) {{\n", expr(ctx, *cond)?.0);
                for s in body {
                    stmts(ctx, *s, w, ind + 1)?;
                }
            }
            pad(w, ind);
            *w += if else_.is_empty() { "}\n" } else { "} else {\n" };
            for s in else_ {
                stmts(ctx, *s, w, ind + 1)?;
            }
            if !else_.is_empty() {
                pad(w, ind);
                *w += "}\n";
            }
        }
        While { cond, body, else_ } if else_.is_empty() => {
            pad(w, ind);
            *w += &format!("while ({}) {{\n", expr(ctx, *cond)?.0);
            for s in body {
                stmts(ctx, *s, w, ind + 1)?;
            }
            pad(w, ind);
            *w += "}\n";
        }
        For { vars, iter, body, else_ }
            if vars.len() == 1 && else_.is_empty() =>
        {
            crate::emit_for::for_loop(ctx, &vars[0], *iter, body, w, ind)?;
        }
        Seq { body } => {
            for s in body {
                stmts(ctx, *s, w, ind)?;
            }
        }
        Break => {
            pad(w, ind);
            *w += "break;\n";
        }
        Continue => {
            pad(w, ind);
            *w += "continue;\n";
        }
        Pass => {}
        _ => return None,
    }
    Some(())
}
