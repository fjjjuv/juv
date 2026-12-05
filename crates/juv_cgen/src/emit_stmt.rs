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
}

fn pad(w: &mut String, n: usize) {
    w.push_str(&"  ".repeat(n));
}

pub(crate) fn stmts(
    ctx: &mut Ctx,
    id: NodeId,
    w: &mut String,
    ind: usize,
) -> Option<()> {
    use NodeKind::*;
    match ctx.g.kind(id) {
        Return(e) => {
            let (s, t) = expr(ctx, *e)?;
            if !crate::ty::is_num(t) {
                return None; // retours de listes : v1 non supportés
            }
            match ctx.ret {
                None => ctx.ret = Some(t),
                Some(r) if r == t => {}
                _ => return None, // types de retour mixtes → refus
            }
            pad(w, ind);
            if t == Ty::Float {
                *w += &format!("return juv_d2i({s});\n");
            } else {
                *w += &format!("return {s};\n");
            }
        }
        Assign { name, value, .. } => {
            let (s, _) = expr(ctx, *value)?;
            pad(w, ind);
            *w += &format!("{name} = {s};\n");
        }
        ExprStmt(e) => {
            pad(w, ind);
            *w += &format!("{};\n", expr(ctx, *e)?.0);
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
