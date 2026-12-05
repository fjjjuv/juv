//! Émission C d'une fn Juv — sous-ensemble numérique (v1) :
//! params int/float/bool, vars locales typées, retour Int/Float/Bool
//! (Float en bit-patterns — ABI int64_t universelle).
//!
//! stmts : return, assign locale, expr-stmt, if/elif/else, while (sans
//! else), for `x in range(..)` (sans else), break/continue/pass, seq.
//! Tout le reste → `None` : la fn reste interprétée (déopt C9).

use crate::c_name;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeMap;

/// Signature des fns compilables du module : nom → (params, retour).
/// Le retour est une estimation de point fixe (recalcule à chaque
/// passe — les appels croisés la consomment).
pub type Sigs = BTreeMap<String, (Vec<Ty>, Ty)>;

/// Émet `int64_t juv_<name>(args…)` → `Some((src, ret))` ; `None` =
/// hors périmètre. `ptys` = types des params (signature cristal).
pub fn emit_fn(
    g: &Graph,
    name: &str,
    params: &[String],
    ptys: &[Ty],
    body: &[NodeId],
    sigs: &Sigs,
) -> Option<(String, Ty)> {
    if params.len() != ptys.len() {
        return None;
    }
    // Sans Return final, un chemin peut tomber sur `None` en Juv alors
    // que le C rendrait 0 → refus (correctif du bug de fallthrough).
    if !matches!(g.kind(*body.last()?), NodeKind::Return(_)) {
        return None;
    }
    let mut vars = BTreeMap::new();
    for (p, t) in params.iter().zip(ptys) {
        vars.insert(p.clone(), *t);
    }
    let mut ctx = Ctx { g, vars, sigs, ret: None };
    // Pré-passe : type de chaque variable (ordre d'apparition ;
    // réassignation d'un autre type → refus).
    for s in body {
        crate::emit_vars::collect_vars(&mut ctx, *s)?;
    }
    // Signature C : tout paramètre = slot int64_t ; float → `_p`
    // puis `double p` en prologue.
    let args: Vec<String> = params
        .iter()
        .zip(ptys)
        .map(|(p, t)| match t {
            Ty::Float => format!("int64_t _{p}"),
            _ => format!("int64_t {p}"),
        })
        .collect();
    let mut w = format!("int64_t {}({}) {{\n", c_name(name), args.join(", "));
    for (p, t) in params.iter().zip(ptys) {
        if *t == Ty::Float {
            w += &format!("  double {p} = juv_i2d(_{p});\n");
        }
    }
    // Locaux hissés (typés) — portée Juv = fn entière.
    let locals: Vec<(&String, Ty)> = ctx
        .vars
        .iter()
        .filter(|(n, _)| !params.contains(n))
        .map(|(n, t)| (n, *t))
        .collect();
    if !locals.is_empty() {
        for (l, t) in locals {
            let ct = if t == Ty::Float { "double" } else { "int64_t" };
            w += &format!("  {ct} {l};\n");
        }
    }
    for s in body {
        stmts(&mut ctx, *s, &mut w, 1)?;
    }
    w += "}\n";
    Some((w, ctx.ret?))
}
