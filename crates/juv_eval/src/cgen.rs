//! Codegen cristal (E2) : les fns dont la signature tracée est
//! monomorphe sont émises en C, compilées en bibliothèque partagée
//! et enregistrées — `call_func` les dispatche en natif.
//! Double point fixe borné à 8 passes : `alive` rétrécit tant qu'une
//! fn appelle une absente (sinon le C ne linkerait pas) ; `ret`
//! monte Int→Float→… (les appels croisés la consomment).

use crate::eval_stmt::collect_fns_pub;
use juv_cgen::{emit_fn, parse_sig, Sigs, Ty};
use juv_gsp::{Graph, NodeId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Seuil de chaleur : preuves d'appels cumulées requises pour
/// compiler une fn en C (garanties graduées — le JIT ne se
/// déclenche que sur les chemins prouvés chauds). Configurable
/// via `JUV_CRYSTAL_HOT` (défaut 8).
pub(crate) fn hot() -> u64 {
    static H: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *H.get_or_init(|| {
        std::env::var("JUV_CRYSTAL_HOT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8)
    })
}

/// Compile les fns cristallisables de `g` → `lib_path`. Retourne le
/// nombre de fns natives enregistrées (0 = tout reste interprété).
/// `root` = module racine (pour `juv_main`) — `g.root` n'est pas
/// toujours renseigné sur le chemin `load()` normal.
pub fn crystal_codegen(g: &Graph, root: NodeId, lib_path: &Path) -> usize {
    crate::cgen_prescan::prescan_structs(g);
    let fns = collect_fns_pub(g);
    let crystal = crate::traces::crystal_map();
    // Candidates : structure simple + une seule signature observée,
    // entièrement numérique (int/float/bool — le reste est refusé)
    // **et CHAUDE** : la cristallisation se mérite — sous `HOT`
    // preuves cumulées (PRF du `.gspdb`) la fn reste interprétée
    // (une fn appelée une fois au trace ne paie pas gcc).
    let dbg = std::env::var("JUV_CG_DEBUG").is_ok();
    if dbg {
        eprintln!("[cg] fns={:?} crystal={:?}", fns.iter().map(|f| &f.name).collect::<Vec<_>>(), crystal.keys().collect::<Vec<_>>());
    }
    let mut ptys: BTreeMap<String, Vec<Ty>> = BTreeMap::new();
    for f in &fns {
        let ok = !f.gen
            && f.star.is_none()
            && f.kw.is_none()
            && f.defaults.iter().all(|d| d.is_none())
            && (f.static_
                || crate::traces::cs_proofs(&f.name)
                    // Baseline `.gspdb` + preuves de CE run —
                    // le re-cristal à chaud voit la chaleur réelle.
                    .map(|b| b + crate::traces::rt_proofs(&f.name))
                    .is_none_or(|n| n >= hot()));
        // arité >8 → signature tableau `f(int64_t* a)` côté emit
        let sig_num = crystal
            .get(&f.name)
            .filter(|s| s.len() == 1)
            .and_then(|s| parse_sig(s.iter().next().unwrap()));
        if dbg {
            eprintln!("[cg] {} ok={} sig={:?} cs={:?}", f.name, ok, sig_num.is_some(), crate::traces::cs_proofs(&f.name));
        }
        if ok {
            if let Some(t) = sig_num.filter(|t| t.len() == f.params.len()) {
                ptys.insert(f.name.clone(), t);
            } else if f.static_ {
                eprintln!(
                    "[@static] '{}' : pas de signature monomorphe tracée",
                    f.name
                );
            }
        }
    }
    // pas de `return 0` quand ptys est vide : un module « tout
    // top-level » peut encore être 100 % natif via `juv_main`.
    let mut alive: BTreeSet<String> = ptys.keys().cloned().collect();
    let mut ret: BTreeMap<String, Ty> =
        alive.iter().map(|n| (n.clone(), Ty::Int)).collect();
    let mut emitted: Vec<(String, String, Ty)> = Vec::new();
    for _ in 0..8 {
        let sigs: Sigs = alive
            .iter()
            .map(|n| (n.clone(), (ptys[n].clone(), ret[n])))
            .collect();
        emitted.clear();
        let mut stable_ret = true;
        for f in &fns {
            if !alive.contains(&f.name) {
                continue;
            }
            match emit_fn(g, &f.name, &f.params, &ptys[&f.name], &f.body, &sigs) {
                Some((src, r)) => {
                    if ret[&f.name] != r {
                        ret.insert(f.name.clone(), r);
                        stable_ret = false;
                    }
                    emitted.push((f.name.clone(), src, r));
                }
                None => {} // hors périmètre → mort
            }
        }
        let now: BTreeSet<String> =
            emitted.iter().map(|(n, _, _)| n.clone()).collect();
        let done = now == alive && stable_ret;
        alive = now;
        if done {
            break;
        }
    }
    let mut c = String::from(crate::cgen_preamble::PREAMBLE);
    // Prototypes int64_t universels (récursion mutuelle possible) ;
    // arité >8 → `f(int64_t* a)` (tableau, voir emit.rs).
    for n in &alive {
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
    for (_, src, _) in &emitted {
        c += src;
    }
    // `juv_main` : module entier compilé si tout le top-level
    // exécutable entre dans le périmètre (déclarations pures
    // sautées, déclarations à effet de bord → refus).
    let sigs_final: Sigs = ret
        .iter()
        .map(|(n, t)| (n.clone(), (ptys[n].clone(), *t)))
        .collect();
    let has_main =
        juv_cgen::emit_main(g, g.root.unwrap_or(root), &sigs_final)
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
    if !crate::cgsha::fresh(lib_path, &c) {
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
    juv_cgen::load_and_register(lib_path, &syms)
}
