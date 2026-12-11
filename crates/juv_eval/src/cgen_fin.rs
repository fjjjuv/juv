//! Finalisation du cristal : assemblage du source C (préambule +
//! prototypes + fns émises + `juv_main`), cache `.cg.sha`,
//! `build_lib` + `load_and_register` avec réparation d'une dll
//! corrompue (rebuild une fois, pas de boucle).

use juv_cgen::{Sigs, Ty};
use juv_gsp::{Graph, NodeId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Retourne le nombre de fns natives enregistrées.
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
    let mut c = String::from(crate::cgen_preamble::PREAMBLE);
    // Prototypes int64_t universels (récursion mutuelle possible) ;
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
    // `juv_main` : module entier compilé si tout le top-level
    // exécutable entre dans le périmètre (déclarations pures
    // sautées, déclarations à effet de bord → refus).
    let sigs_final: Sigs = ret
        .iter()
        .map(|(n, t)| (n.clone(), (ptys[n].clone(), *t)))
        .collect();
    let has_main = juv_cgen::emit_main(g, g.root.unwrap_or(root), &sigs_final)
        .map(|src| {
            c += &src;
        })
        .is_some();
    if emitted.is_empty() && !has_main {
        if dbg {
            eprintln!("[cg] rien d'émis — fns/top-level hors périmètre");
        }
        return 0;
    }
    let was_fresh = crate::cgsha::fresh(lib_path, &c);
    if !was_fresh {
        if let Err(e) = juv_cgen::build_lib(&c, lib_path) {
            eprintln!("cristal: compilation C : {e}");
            return 0;
        }
        crate::cgsha::stamp(lib_path, &c);
    }
    let mut syms: Vec<(String, String, Vec<Ty>, Ty)> = alive
        .iter()
        .map(|n| (n.clone(), juv_cgen::c_name(n), ptys[n].clone(), ret[n]))
        .collect();
    if has_main {
        syms.push(("__main".into(), "juv_main".into(), Vec::new(), Ty::Int));
    }
    let got = juv_cgen::load_and_register(lib_path, &syms);
    // dll « fraîche » mais symboles absents = fichier corrompu ou
    // périmé (abi différente) → rebuild une fois, pas de boucle.
    if was_fresh
        && syms.iter().any(|(j, ..)| juv_cgen::native_sig(j).is_none())
        && juv_cgen::build_lib(&c, lib_path).is_ok()
    {
        crate::cgsha::stamp(lib_path, &c);
        return juv_cgen::load_and_register(lib_path, &syms);
    }
    got
}
