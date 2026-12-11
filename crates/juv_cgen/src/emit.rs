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

/// Tous les chemins de `body` finissent-ils par `return` ?
/// (`if` sans `else` → non : la branche vide tombe sur `none`.)
fn ends_return(g: &Graph, body: &[NodeId]) -> bool {
    use NodeKind::*;
    match body.last() {
        Some(&s) => match g.kind(s) {
            Return(_) | ExprStmt(_) => true, // ExprStmt = retour implicite
            If { arms, else_ } => {
                !else_.is_empty()
                    && ends_return(g, else_)
                    && arms.iter().all(|a| match g.kind(*a) {
                        Arm { body, .. } => ends_return(g, body),
                        _ => false,
                    })
            }
            Seq { body } => ends_return(g, body),
            _ => false,
        },
        None => false,
    }
}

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
    // Tous les chemins doivent finir par `return` : un fallthrough
    // rendrait `none` en Juv mais 0 en C → refus (bug historique).
    // Accepté aussi : `if…elif…else` dont CHAQUE branche retourne
    // (`def f: if c: return 1 else: return 2` — couverture ++).
    if !ends_return(g, body) {
        return None;
    }
    let mut vars = BTreeMap::new();
    for (p, t) in params.iter().zip(ptys) {
        vars.insert(p.clone(), *t);
    }
    let mut ctx = Ctx {
        g,
        vars,
        sigs,
        ret: None,
        ens: Vec::new(),
        reads: std::cell::RefCell::new(std::collections::BTreeSet::new()),
    };
    // Pré-passe : type de chaque variable (ordre d'apparition ;
    // réassignation d'un autre type → refus).
    for s in body {
        crate::emit_vars::collect_vars(&mut ctx, *s)?;
    }
    // Signature C : tout paramètre = slot int64_t ; float → `_p`
    // puis `double p` en prologue. Arité >8 → `f(int64_t* a)`.
    let arr = params.len() > 8;
    let mut w = if arr {
        format!("int64_t {}(int64_t* a) {{\n", c_name(name))
    } else {
        let args: Vec<String> = params
            .iter()
            .zip(ptys)
            .map(|(p, t)| match t {
                Ty::Float => format!("int64_t _{p}"),
                _ => format!("int64_t {p}"),
            })
            .collect();
        format!("int64_t {}({}) {{\n", c_name(name), args.join(", "))
    };
    for (i, (p, t)) in params.iter().zip(ptys).enumerate() {
        match (t, arr) {
            (Ty::Float, true) => {
                w += &format!("  double {p} = juv_i2d(a[{i}]);\n");
            }
            (Ty::Float, false) => {
                w += &format!("  double {p} = juv_i2d(_{p});\n");
            }
            (_, true) => w += &format!("  int64_t {p} = a[{i}];\n"),
            _ => {}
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
    let (last, head) = body.split_last().unwrap();
    for s in head {
        stmts(&mut ctx, *s, &mut w, 1)?;
    }
    crate::emit_tail::stmts_tail(&mut ctx, *last, &mut w, 1)?;
    w += "}\n";
    // Auto-récursion → wrapper compteur de profondeur (emit_rec).
    w = crate::emit_rec::wrap_if_rec(g, name, params, ptys, body, arr, w);
    Some((w, ctx.ret?))
}
