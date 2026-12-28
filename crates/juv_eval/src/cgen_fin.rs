//! Finalisation du cristal : assemblage du source C (préambule +
//! prototypes + fns émises + `juv_main`), cache `.cg.sha`,
//! `build_lib` + `load_and_register` with repair of a corrupt
//! dll (rebuild once, no loop).

use juv_cgen::{Sigs, Ty};
use juv_gsp::{Graph, NodeId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Returns the number of registered native fns.
pub(crate) fn finish_lib(
    g: &Graph,
    root: NodeId,
    lib_path: &Path,
    alive: &BTreeSet<String>,
    emitted: &[(String, String, Ty)],
    ptys: &BTreeMap<String, Vec<Ty>>,
    ret: &BTreeMap<String, Ty>,
    dbg: bool,
) -> usize {
    let mut c =
        String::from(crate::cgen_preamble::PREAMBLE) + crate::cgen_preamble2::PREAMBLE2;
    // Universal int64_t prototypes (mutual recursion possible);
    // arité >8 → `f(int64_t* a)` (tableau, voir emit.rs).
    for n in alive {
        if ptys[n].len() > 8 {
            c += &format!("int64_t {}(int64_t* a);\n", juv_cgen::c_name(n));
        } else {
            let ps: Vec<_> = ptys[n].iter().map(|_| "int64_t").collect();
            c += &format!(
                "int64_t {}({});\n",
                juv_cgen::c_name(n),
                ps.join(",")
            );
        }
    }
    for (_, src, _) in emitted {
        c += src;
    }
    // `juv_main`: whole module compiled if all executable
    // top-level fits the scope (pure declarations
    // skipped, side-effect declarations → refused).
    // `ret` contient AUSSI les fns refusées (dead) — ne garder
    // que `alive` sinon `juvf_<dead>` est appelé sans prototype
    // ni corps (implicit declaration — B17/B34).
    let sigs_final: Sigs = ret
        .iter()
        .filter(|(n, _)| alive.contains(*n))
        .map(|(n, t)| (n.clone(), (ptys[n].clone(), *t)))
        .collect();
    let has_main = juv_cgen::emit_main(g, g.root.unwrap_or(root), &sigs_final)
        .map(|src| {
            c += &src;
        })
        .is_some();
    if emitted.is_empty() && !has_main {
        if dbg {
            eprintln!("{}", juv_rt::terr!("[cg] nothing emitted — fns/top-level out of scope", "[cg] rien d'émis — fns/top-level hors périmètre"));
        }
        return 0;
    }
    let was_fresh = crate::cgsha::fresh(lib_path, &c);
    if !was_fresh {
        if let Err(e) = juv_cgen::build_lib(&c, lib_path) {
            eprintln!("{}", juv_rt::terr!("crystal: C compilation failed: {e}", "cristal : compilation C : {e}"));
            return 0;
        }
        crate::cgsha::stamp(lib_path, &c);
    }
    let mut syms: Vec<(String, String, Vec<Ty>, Ty)> = alive
        .iter()
        .map(|n| (n.clone(), juv_cgen::c_name(n), ptys[n].clone(), ret[n]))
        .collect();
    if has_main {
        syms.push(("__main".into(), "juv_module_main".into(), Vec::new(), Ty::Int));
    }
    let got = juv_cgen::load_and_register(lib_path, &syms);
    // "fresh" dll but missing symbols = corrupt or
    // stale file (different abi) → rebuild once, no loop.
    if was_fresh
        && syms.iter().any(|(j, ..)| juv_cgen::native_sig(j).is_none())
        && juv_cgen::build_lib(&c, lib_path).is_ok()
    {
        crate::cgsha::stamp(lib_path, &c);
        return juv_cgen::load_and_register(lib_path, &syms);
    }
    got
}
