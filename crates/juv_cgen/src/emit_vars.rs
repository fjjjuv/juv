//! Pré-passe de typage : `collect_vars` enregistre le type de chaque
//! variable assignée (portée Juv = fn entière → déclarations hissées).
//! Réassignation d'un autre type → `None` (fn refusée).

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;
use juv_gsp::NodeKind::*;

pub(crate) fn collect_vars(ctx: &mut Ctx, id: NodeId) -> Option<()> {
    match ctx.g.kind(id) {
        Assign { name, value, .. } => {
            let (_, t) = expr(ctx, *value)?;
            match ctx.vars.get(name) {
                Some(v) if *v == t => {}
                None => {
                    ctx.vars.insert(name.clone(), t);
                }
                _ => return None,
            }
        }
        For { vars, iter, body, .. } => {
            let Call { func, args } = ctx.g.kind(*iter) else {
                return None;
            };
            if !matches!(ctx.g.kind(*func), Ident(n) if n == "range")
                || vars.len() != 1
                || args.len() > 3
            {
                return None;
            }
            for a in args {
                if expr(ctx, *a)?.1 != Ty::Int {
                    return None; // range exige des int
                }
            }
            match ctx.vars.get(&vars[0]) {
                None => {
                    ctx.vars.insert(vars[0].clone(), Ty::Int);
                }
                Some(Ty::Int) => {}
                _ => return None,
            }
            for b in body {
                collect_vars(ctx, *b)?;
            }
        }
        _ => {
            let mut out = Some(());
            juv_gsp::children::map_children(ctx.g.kind(id), &mut |c| {
                if out.is_some() {
                    out = collect_vars(ctx, c);
                }
                c
            });
            out?;
        }
    }
    Some(())
}
