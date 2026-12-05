//! Pré-passe de typage : `collect_vars` enregistre le type de chaque
//! variable assignée (portée Juv = fn entière → déclarations hissées).
//! Réassignation d'un autre type → `None` (fn refusée).

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::{elem, Ty};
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
            if vars.len() != 1 {
                return None;
            }
            // `for x in xs` (liste) ou `for v in range(..)` (ints).
            let elem_ty = match ctx.g.kind(*iter) {
                Ident(n) => ctx.vars.get(n).and_then(|t| elem(*t)),
                Call { func, args }
                    if matches!(ctx.g.kind(*func), Ident(n) if n == "range")
                        && args.len() <= 3 =>
                {
                    for a in args {
                        if expr(ctx, *a)?.1 != Ty::Int {
                            return None; // range exige des int
                        }
                    }
                    Some(Ty::Int)
                }
                _ => None,
            };
            let Some(et) = elem_ty else { return None };
            match ctx.vars.get(&vars[0]) {
                None => {
                    ctx.vars.insert(vars[0].clone(), et);
                }
                Some(v) if *v == et => {}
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
