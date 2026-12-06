//! Codegen cristal (E2) : les fns dont la signature tracée est
//! monomorphe sont émises en C, compilées en bibliothèque partagée
//! et enregistrées — `call_func` les dispatche en natif.
//! Double point fixe borné à 8 passes : `alive` rétrécit tant qu'une
//! fn appelle une absente (sinon le C ne linkerait pas) ; `ret`
//! monte Int→Float→… (les appels croisés la consomment).

use crate::eval_stmt::collect_fns_pub;
use juv_cgen::{emit_fn, parse_sig, Sigs, Ty};
use juv_gsp::Graph;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Seuil de chaleur : preuves d'appels cumulées requises pour
/// compiler une fn en C (garanties graduées — le JIT ne se
/// déclenche que sur les chemins prouvés chauds). Configurable
/// via `JUV_CRYSTAL_HOT` (défaut 8).
fn hot() -> u64 {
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
pub fn crystal_codegen(g: &Graph, lib_path: &Path) -> usize {
    let fns = collect_fns_pub(g);
    let crystal = crate::traces::crystal_map();
    // Candidates : structure simple + une seule signature observée,
    // entièrement numérique (int/float/bool — le reste est refusé)
    // **et CHAUDE** : la cristallisation se mérite — sous `HOT`
    // preuves cumulées (PRF du `.gspdb`) la fn reste interprétée
    // (une fn appelée une fois au trace ne paie pas gcc).
    let mut ptys: BTreeMap<String, Vec<Ty>> = BTreeMap::new();
    for f in &fns {
        let ok = !f.gen
            && f.star.is_none()
            && f.kw.is_none()
            && f.defaults.iter().all(|d| d.is_none())
            && (f.static_
                || crate::traces::cs_proofs(&f.name)
                    .is_none_or(|n| n >= hot()));
        // arité >8 → signature tableau `f(int64_t* a)` côté emit
        let sig_num = crystal
            .get(&f.name)
            .filter(|s| s.len() == 1)
            .and_then(|s| parse_sig(s.iter().next().unwrap()));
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
    if ptys.is_empty() {
        return 0;
    }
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
    if emitted.is_empty() {
        return 0;
    }
    // Préambule : helpers bit-patterns + floor-div int + maths.
    let mut c = String::from(
        "#include <stdint.h>\n#include <string.h>\n#include <math.h>\n\
         static double juv_i2d(int64_t b){double d;memcpy(&d,&b,8);return d;}\n\
         static int64_t juv_d2i(double d){int64_t b;memcpy(&b,&d,8);return b;}\n\
         static int64_t juv_fdiv(int64_t a,int64_t b){\
         int64_t q=a/b,r=a%b;return (r!=0&&((r<0)!=(b<0)))?q-1:q;}\n\
         static int64_t juv_rb[4100];\n\
         static int64_t juv_ulen(const char*s){int64_t n=0;\
         while(*s){if((*s&0xC0)!=0x80)n++;s++;}return n;}\n\
         static char juv_sb[65536];\n\
         static int64_t juv_scat(int64_t a,int64_t b){size_t n=0;\
         const char*p=(const char*)a;while(*p&&n<65530)juv_sb[n++]=*p++;\
         p=(const char*)b;while(*p&&n<65530)juv_sb[n++]=*p++;\
         juv_sb[n]=0;return(int64_t)juv_sb;}\n\
         static int64_t juv_dfind(int64_t*b,int64_t k){\
         int64_t n=b[1];for(int64_t i=0;i<n;i++)\
         if(b[3+2*i]==k)return i;return -1;}\n\
         static int64_t juv_dfindS(int64_t*b,int64_t k){\
         int64_t n=b[1];for(int64_t i=0;i<n;i++)\
         if(!strcmp((char*)b[3+2*i],(char*)k))return i;return -1;}\n\
         static int64_t juv_dget(int64_t*b,int64_t k){\
         int64_t i=juv_dfind(b,k);if(i<0){b[0]=1;return 0;}\
         return b[4+2*i];}\n\
         static int64_t juv_dgetS(int64_t*b,int64_t k){\
         int64_t i=juv_dfindS(b,k);if(i<0){b[0]=1;return 0;}\
         return b[4+2*i];}\n\
         static int64_t juv_sin(int64_t*b,int64_t x){\
         int64_t n=b[1];for(int64_t i=0;i<n;i++)\
         if(b[3+i]==x)return 1;return 0;}\n\
         static int64_t juv_sinS(int64_t*b,int64_t x){\
         int64_t n=b[1];for(int64_t i=0;i<n;i++)\
         if(!strcmp((char*)b[3+i],(char*)x))return 1;return 0;}\n\
         static int64_t juv_err;\n\
         int64_t juv_get_err(){int64_t e=juv_err;juv_err=0;return e;}\n",
    );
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
    if juv_cgen::build_lib(&c, lib_path).is_err() {
        return 0;
    }
    let syms: Vec<(String, String, Vec<Ty>, Ty)> = alive
        .iter()
        .map(|n| (n.clone(), juv_cgen::c_name(n), ptys[n].clone(), ret[n]))
        .collect();
    juv_cgen::load_and_register(lib_path, &syms)
}
