//! Codegen cristal (E2) : les fns dont la signature tracée est
//! monomorphe-int sont émises en C, compilées en bibliothèque partagée
//! et enregistrées — `call_func` les dispatche en natif.
//!
//! Point fixe sur l'ensemble `known` : une fn appelant une fn non
//! émettable n'est pas compilée non plus (sinon le C ne linkerait pas) —
//! on retire jusqu'à stabilité.

use crate::eval_stmt::collect_fns_pub;
use juv_gsp::Graph;
use std::collections::BTreeSet;
use std::path::Path;

/// Compile les fns cristallisables de `g` → `lib_path`. Retourne le
/// nombre de fns natives enregistrées (0 = tout reste interprété).
pub fn crystal_codegen(g: &Graph, lib_path: &Path) -> usize {
    let fns = collect_fns_pub(g);
    let crystal = crate::traces::crystal_map();
    // Candidates : une seule signature observée, tous args "int".
    let mono_int = |name: &str| -> bool {
        match crystal.get(name) {
            Some(s) if s.len() == 1 => {
                s.iter().next().unwrap().split(',').all(|t| t == "int")
            }
            _ => false,
        }
    };
    let candidates: Vec<_> = fns
        .iter()
        .filter(|f| {
            !f.gen
                && f.star.is_none()
                && f.kw.is_none()
                && f.defaults.iter().all(|d| d.is_none())
                && mono_int(&f.name)
        })
        .collect();
    if candidates.is_empty() {
        return 0;
    }
    // Point fixe : `known` rétrécit tant qu'une fn appelle une absente.
    let mut known: BTreeSet<String> =
        candidates.iter().map(|f| f.name.clone()).collect();
    let mut emitted: Vec<(String, String)> = Vec::new(); // (juv_name, src)
    loop {
        emitted.clear();
        for f in &candidates {
            if !known.contains(&f.name) {
                continue;
            }
            let k = |n: &str| known.contains(n);
            match juv_cgen::emit_fn(g, &f.name, &f.params, &f.body, &k) {
                Some(src) => emitted.push((f.name.clone(), src)),
                None => {
                    known.remove(&f.name); // hors périmètre → deopt
                }
            }
        }
        let now: BTreeSet<String> =
            emitted.iter().map(|(n, _)| n.clone()).collect();
        if now == known {
            break;
        }
        known = now;
    }
    if emitted.is_empty() {
        return 0;
    }
    let mut c = String::from(
        "#include <stdint.h>\n\
         static int64_t juv_fdiv(int64_t a, int64_t b){\
         int64_t q=a/b,r=a%b;return (r!=0&&((r<0)!=(b<0)))?q-1:q;}\n",
    );
    // Prototypes (récursion mutuelle possible).
    for f in &candidates {
        if known.contains(&f.name) {
            let ps: Vec<_> = f.params.iter().map(|_| "int64_t").collect();
            c += &format!("int64_t {}({});\n", juv_cgen::c_name(&f.name), ps.join(","));
        }
    }
    for (_, src) in &emitted {
        c += src;
    }
    if juv_cgen::build_lib(&c, lib_path).is_err() {
        return 0;
    }
    let syms: Vec<(String, String, usize)> = candidates
        .iter()
        .filter(|f| known.contains(&f.name))
        .map(|f| (f.name.clone(), juv_cgen::c_name(&f.name), f.params.len()))
        .collect();
    juv_cgen::load_and_register(lib_path, &syms)
}
