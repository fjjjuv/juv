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
            // Promotion Int→Float : la var n'a été lue dans AUCUN
            // statement précédent (capture avant `expr` — une lecture
            // dans sa propre RHS lit l'ancienne valeur, numériquement
            // identique en double) → la phase Int était invisible,
            // promouvoir ne change rien d'observable.
            let read_int = ctx.reads.borrow().contains(name);
            let (_, t) = expr(ctx, *value)?;
            match ctx.vars.get(name) {
                Some(v) if *v == t => {}
                Some(&Ty::Int) if t == Ty::Float && !read_int => {
                    ctx.vars.insert(name.clone(), Ty::Float);
                }
                None => {
                    ctx.vars.insert(name.clone(), t);
                }
                _ => return None,
            }
        }
        For { vars, iter, body, .. } => {
            // `for x in xs` (liste/set), `for k[,v] in d` (dict) ou
            // `for v in range(..)` (ints) — 2 cibles = dict paires.
            let tys: &[Ty] = match ctx.g.kind(*iter) {
                Ident(n) => match ctx.vars.get(n) {
                    Some(t) if crate::ty::dkv(*t).is_some() && vars.len() <= 2 => {
                        let (kt, vt) = crate::ty::dkv(*t).unwrap();
                        if vars.len() == 1 {
                            &[kt][..]
                        } else {
                            &[kt, vt][..]
                        }
                    }
                    Some(t) if vars.len() == 1 => {
                        match elem(*t) {
                            Some(et) => &[et][..],
                            None => return None,
                        }
                    }
                    _ => return None,
                },
                Call { func, args }
                    if matches!(ctx.g.kind(*func), Ident(n) if n == "range")
                        && args.len() <= 3
                        && vars.len() == 1 =>
                {
                    for a in args {
                        if expr(ctx, *a)?.1 != Ty::Int {
                            return None; // range exige des int
                        }
                    }
                    &[Ty::Int][..]
                }
                _ => return None,
            };
            if vars.len() != tys.len() {
                return None;
            }
            for (v, et) in vars.iter().zip(tys) {
                match ctx.vars.get(v) {
                    None => {
                        ctx.vars.insert(v.clone(), *et);
                    }
                    Some(x) if *x == *et => {}
                    _ => return None,
                }
            }
            for b in body {
                collect_vars(ctx, *b)?;
            }
        }
        SComp { expr: e, vars, iter, cond } => {
            // `{x for x in it}` — la var de compréhension reçoit le
            // type de l'élément itéré (range→Int, collection→elem,
            // dict→clé) ; corps visité pour les assigns imbriqués.
            if vars.len() != 1 {
                return None;
            }
            let et = match ctx.g.kind(*iter) {
                Ident(n) => match ctx.vars.get(n) {
                    Some(t) if crate::ty::dkv(*t).is_some() => {
                        crate::ty::dkv(*t).unwrap().0
                    }
                    Some(t) => elem(*t)?,
                    _ => return None,
                },
                Call { func, args }
                    if matches!(ctx.g.kind(*func), Ident(n) if n == "range")
                        && args.len() <= 3 =>
                {
                    Ty::Int
                }
                _ => return None,
            };
            match ctx.vars.get(&vars[0]) {
                None => {
                    ctx.vars.insert(vars[0].clone(), et);
                }
                Some(x) if *x == et => {}
                _ => return None,
            }
            collect_vars(ctx, *e)?;
            if let Some(c) = cond {
                collect_vars(ctx, *c)?;
            }
        }
        // `Ident` hors `expr()` (ExprStmt/cond…) : lecture réelle
        // pendant la collecte → enregistrée pour la promotion.
        Ident(n) => {
            ctx.reads.borrow_mut().insert(n.clone());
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
