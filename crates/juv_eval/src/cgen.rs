//! Crystal codegen (E2): fns whose traced signature is
//! monomorphic are emitted to C, compiled into a shared library
//! and registered — `call_func` dispatches to them natively.
//! Double fixed-point capped at 8 passes: `alive` shrinks while
//! a fn calls an absent one (else the C wouldn't link); `ret`
//! widens Int→Float→… (cross calls consume it).

use crate::eval_stmt::collect_fns_pub;
use juv_cgen::{emit_fn, parse_sig, Sigs, Ty};
use juv_gsp::{Graph, NodeId};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Heat threshold: cumulative call proofs required to
/// compile a fn to C (graduated guarantees — the JIT only
/// fires on paths proven hot). Configurable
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

/// Compiles crystallizable fns of `g` → `lib_path`. Returns the
/// number of registered native fns (0 = everything stays interpreted).
/// `root` = root module (for `juv_main`) — `g.root` isn't
/// always set on the normal `load()` path.
pub fn crystal_codegen(g: &Graph, root: NodeId, lib_path: &Path) -> usize {
    crate::cgen_prescan::prescan_structs(g);
    let fns = collect_fns_pub(g);
    // Signatures : `.gspdb`/`.juvtraces` ∪ celles apprises à
    // chaud ce run (auto-crystal — `LEARNED` vide sans ça).
    let mut crystal = crate::traces::crystal_map();
    for (n, ss) in crate::cgen_hot::learned_map() {
        crystal.entry(n).or_default().extend(ss);
    }
    // Candidates: simple structure + a single observed signature,
    // fully numeric (int/float/bool — the rest is refused)
    // **and HOT**: crystallization must be earned — under `HOT`
    // cumulative proofs (`.gspdb` PRF) the fn stays interpreted
    // (a fn called once during trace doesn't pay for gcc).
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
                    // hot re-crystal sees the real heat.
                    .map(|b| b + crate::traces::rt_proofs(&f.name))
                    .is_none_or(|n| n >= hot()));
        // arity >8 → array signature `f(int64_t* a)` on the emit side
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
                    "{}",
                    juv_rt::terr!(
                        "[@static] '{}': no traced monomorphic signature",
                        "[@static] '{}' : pas de signature monomorphe tracée",
                        f.name
                    )
                );
            }
        }
    }
    // no `return 0` when ptys is empty: an "all
    // top-level" module can still be 100% native via `juv_main`.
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
                None => {} // out of scope → dead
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
    let got = crate::cgen_fin::finish_lib(
        g, root, lib_path, &alive, &emitted, &ptys, &ret, dbg,
    );
    // Post-sweep : fns émises → `CRYSTAL` (dispatch natif +
    // deopt gate) ; candidates refusées → `DEAD` (fin d'apprent.).
    if got > 0 {
        crate::cgen_hot::adopt_all(&crystal, &alive);
    }
    crate::cgen_hot::mark_dead(
        ptys.keys().filter(|n| !alive.contains(*n)),
    );
    got
}
