//! Émission C d'une fn Juv — sous-ensemble int strict (v0) :
//!
//! stmts : return, assign locale, expr-stmt, if/elif/else, while (sans
//! else), for `x in range(..)` (sans else), break/continue/pass, seq.
//! exprs : Int, Bool, Ident, arith/comparaisons/logiques, ternaire,
//! appel direct vers une fn compilée du même module (`emit_expr`).
//! Tout le reste → `None` : la fn reste interprétée (déopt C9).

use crate::c_name;
use crate::emit_stmt::stmts;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeSet;

/// Émet `int64_t juv_<name>(args…)` ou `None` si non supporté.
/// `known` dit si un nom appelable est compilé dans le même module.
pub fn emit_fn(
    g: &Graph,
    name: &str,
    params: &[String],
    body: &[NodeId],
    known: &dyn Fn(&str) -> bool,
) -> Option<String> {
    // Locaux : tous les noms assignés (hors params) déclarés en tête.
    let mut locals = BTreeSet::new();
    for s in body {
        collect_locals(g, *s, &mut locals);
    }
    for p in params {
        locals.remove(p);
    }
    let args: Vec<String> =
        params.iter().map(|p| format!("int64_t {p}")).collect();
    let mut w = format!("int64_t {}({}) {{\n", c_name(name), args.join(", "));
    if !locals.is_empty() {
        let ls: Vec<String> =
            locals.iter().map(|l| format!("{l} = 0")).collect();
        w += &format!("  int64_t {};\n", ls.join(", "));
    }
    for s in body {
        stmts(&mut w, g, *s, 1, known)?;
    }
    w += "  return 0;\n}\n";
    Some(w)
}

fn collect_locals(g: &Graph, id: NodeId, out: &mut BTreeSet<String>) {
    match g.kind(id) {
        NodeKind::Assign { name, .. } => {
            out.insert(name.clone());
        }
        NodeKind::For { vars, body, .. } => {
            for v in vars {
                out.insert(v.clone());
            }
            for b in body {
                collect_locals(g, *b, out);
            }
        }
        _ => {
            juv_gsp::children::map_children(g.kind(id), &mut |c| {
                collect_locals(g, c, out);
                c
            });
        }
    }
}
