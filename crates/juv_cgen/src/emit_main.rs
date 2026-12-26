//! `juv_module_main` — the WHOLE module compiled: if every top-level
//! executable statement fits the crystal scope,
//! `juv run` delegates the entire program to native code (zero
//! dispatch, zero per-call marshalling — internal calls
//! are direct C calls).

use crate::emit::Sigs;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeMap;

/// Pure declaration (no observable effect at load) → skip;
/// side-effecting declaration → refusal: `juv_module_main` won't run it.
fn decl(g: &Graph, id: NodeId) -> Option<bool> {
    use NodeKind::*;
    Some(match g.kind(id) {
        FnDef { decorators, .. } => decorators.is_empty(),
        Foreign { .. } | ForeignStruct { .. } => true,
        // Class executes its body at load, a decorator is
        // code, an import evaluates the imported module → refusal.
        Class { .. } | Import { .. } | FromImport { .. } => false,
        _ => return None,
    })
}

/// Emits `int64_t juv_module_main()` — `None` if an executable statement
/// leaves the scope (the module stays interpreted, fns keep
/// their individual crystal).
pub fn emit_main(g: &Graph, root: NodeId, sigs: &Sigs) -> Option<String> {
    let dbg = std::env::var_os("JUV_DEBUG_MAIN").is_some();
    let NodeKind::Module(top) = g.kind(root) else {
        if dbg {
            eprintln!("{}", juv_rt::terr!("[main] root kind={:?} (not Module)", "[main] root kind={:?} (pas Module)", g.kind(root)));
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
        builders: std::collections::BTreeSet::new(),
    };
    for s in &exec {
        if crate::emit_vars::collect_vars(&mut ctx, *s).is_none() {
            if dbg {
                eprintln!("[main] collect_vars refuse : {:?}", ctx.g.kind(*s));
            }
            return None;
        }
    }
    ctx.builders = crate::emit_build::builder_vars(g, &exec, &ctx.vars);
    let mut w = String::from("int64_t juv_module_main() {\n");
    for (n, t) in &ctx.vars {
        let ct = if *t == Ty::Float { "double" } else { "int64_t" };
        let z = if ctx.builders.contains(n) { " = 0" } else { "" };
        w += &format!("  {ct} {n}{z};\n");
    }
    for s in &exec {
        if stmts(&mut ctx, *s, &mut w, 1).is_none() {
            if dbg {
                eprintln!("{}", juv_rt::terr!("[main] stmt out of scope: {:?}", "[main] stmt hors périmètre : {:?}", ctx.g.kind(*s)));
            }
            return None;
        }
    }
    w += "  return 0;\n}\n";
    Some(w)
}
