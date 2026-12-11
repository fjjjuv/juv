//! `juv_main` — le module ENTIER compilé : si chaque statement
//! exécutable du top-level entre dans le périmètre cristal,
//! `juv run` délègue tout le programme au code natif (zéro
//! dispatch, zéro marshalling par appel — les appels internes
//! sont des appels C directs).

use crate::emit::Sigs;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeMap;

/// Déclaration pure (pas d'effet observable au chargement) → skip ;
/// déclaration à effet de bord → refus : `juv_main` ne la joue pas.
fn decl(g: &Graph, id: NodeId) -> Option<bool> {
    use NodeKind::*;
    Some(match g.kind(id) {
        FnDef { decorators, .. } => decorators.is_empty(),
        Foreign { .. } | ForeignStruct { .. } => true,
        // Class exécute son corps au chargement, un décorateur est
        // du code, un import évalue le module importé → refus.
        Class { .. } | Import { .. } | FromImport { .. } => false,
        _ => return None,
    })
}

/// Émet `int64_t juv_main()` — `None` si un statement exécutable
/// sort du périmètre (le module reste interprété, les fns gardent
/// leur cristal individuel).
pub fn emit_main(g: &Graph, root: NodeId, sigs: &Sigs) -> Option<String> {
    let dbg = std::env::var_os("JUV_DEBUG_MAIN").is_some();
    let NodeKind::Module(top) = g.kind(root) else {
        if dbg {
            eprintln!("[main] root kind={:?} (pas Module)", g.kind(root));
        }
        return None;
    };
    let mut exec = Vec::new();
    for s in top {
        match decl(g, *s) {
            Some(true) => {}
            Some(false) | None => exec.push(*s),
        }
    }
    let mut ctx = Ctx {
        g,
        vars: BTreeMap::new(),
        sigs,
        ret: None,
        ens: Vec::new(),
        reads: std::cell::RefCell::new(std::collections::BTreeSet::new()),
    };
    for s in &exec {
        if crate::emit_vars::collect_vars(&mut ctx, *s).is_none() {
            if dbg {
                eprintln!("[main] collect_vars refuse : {:?}", ctx.g.kind(*s));
            }
            return None;
        }
    }
    let mut w = String::from("int64_t juv_main() {\n");
    for (n, t) in &ctx.vars {
        let ct = if *t == Ty::Float { "double" } else { "int64_t" };
        w += &format!("  {ct} {n};\n");
    }
    for s in &exec {
        if stmts(&mut ctx, *s, &mut w, 1).is_none() {
            if dbg {
                eprintln!("[main] stmt hors périmètre : {:?}", ctx.g.kind(*s));
            }
            return None;
        }
    }
    w += "  return 0;\n}\n";
    Some(w)
}
