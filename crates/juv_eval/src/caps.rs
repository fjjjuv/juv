//! I-4 PPS v0.5 — Protocole de Pont Sémantique : appels par
//! capacité, sélection par coût **mesuré**.
//! `tri = capable("tri", 1, ["python:heapq.nlargest", "node:lodash.sortBy",
//! "c:sort.dll:sort_i64:int"])` enregistre TOUTES les implémentations
//! disponibles, puis `call_cap` re-résout à chaud à chaque appel :
//! round-robin tant qu'une impl n'a pas `PROBE` échantillons, puis
//! argmin du coût moyen réel (ns CPU mesurés — la localité est
//! capturée : subprocess ≫ dll in-process ≫ fn Juv).

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Échantillons avant qu'une impl soit « mesurée » (sous ce seuil,
/// round-robin d'exploration — l'ε-greedy du dispatch).
const PROBE: u64 = 2;
/// Re-sonde périodique post-convergence (1 pick forcé tous les
/// `REPROBE` appels convergés — le coût mesuré peut dériver).
const REPROBE: u64 = 64;

struct Cap {
    impls: Vec<String>,
    rr: usize,
    /// picks convergés d'affilée — à `REPROBE` on force une
    /// re-sonde (dérive : subprocess qui chauffe, dll qui
    /// dégrade — le argmin figé ne doit pas devenir dogme).
    calm: u64,
}

/// `cap` → impls liées + curseur RR ; `impl` → coût fenêtré.
#[derive(Default)]
struct Caps {
    map: HashMap<String, Cap>,
    cost: HashMap<String, crate::capsw::Cw>,
}

static CAPS: OnceLock<Mutex<Caps>> = OnceLock::new();

fn caps() -> MutexGuard<'static, Caps> {
    CAPS.get_or_init(|| Mutex::new(Caps::default()))
        .lock()
        .unwrap()
}

/// `capable(cap, arité, specs)` → `Builtin(cap)` liée à TOUTES les
/// impls dispo (le coût mesuré décidera à l'appel, pas l'ordre des
/// specs). `None` propagé si aucune spec n'enregistre.
pub fn capable(
    env: &Env,
    cap: &str,
    arity: usize,
    specs: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    let params: Vec<String> =
        (0..arity).map(|i| format!("p{i}")).collect();
    let mut impls = Vec::new();
    for s in specs {
        let Value::Str(spec) = s else {
            return Err(EvalError::new("capable : specs = strings", line));
        };
        if let Some(imp) = crate::capspec::try_spec(env, spec, &params, line)? {
            impls.push(imp);
        }
    }
    if impls.is_empty() {
        return Err(EvalError::new(
            format!("capable '{cap}' : aucune implémentation disponible"),
            line,
        ));
    }
    caps().map.insert(cap.to_string(), Cap { impls, rr: 0, calm: 0 });
    crate::foreign::ext_mark();
    let leaked: &'static str = Box::leak(cap.to_string().into_boxed_str());
    env.set(cap, Value::Builtin(leaked));
    Ok(Value::Builtin(leaked))
}

/// `Some(..)` si `name` est une capacité liée → re-résolution à
/// chaud : choisit l'impl la moins chère **mesurée** (exploration
/// RR tant que non mesurée), chronomètre l'appel, cumule le coût.
pub fn call_cap(
    name: &str,
    args: &[Value],
    line: u32,
    ctx: &crate::eval_expr::Ctx,
    env: &crate::env::Env,
) -> Option<Result<Value, EvalError>> {
    let imp = pick(&mut caps(), name)?;
    let t0 = std::time::Instant::now();
    let r = crate::ffcall::call_foreign(&imp, args, line, ctx, env);
    let ns = t0.elapsed().as_nanos() as u64;
    let mut s = caps();
    s.cost.entry(imp).or_default().push(ns);
    r
}

/// impl → (ns cumulés, n) — `juv trace`/`run` les merge dans
/// `.gspdb` (records `CPC` : la mesure survit entre runs).
pub fn capcost_snapshot() -> std::collections::BTreeMap<String, (u64, u64)> {
    caps()
        .cost
        .iter()
        .map(|(k, v)| (k.clone(), (v.tot, v.n)))
        .collect()
}

/// Sème les coûts mesurés d'un `.gspdb` chargé — `pick` repart
/// informé (les impls déjà échantillonnées skip le RR). Le cumul
/// sème aussi la fenêtre (décision initiale = historique récent).
pub fn capcost_load(m: &std::collections::BTreeMap<String, (u64, u64)>) {
    let mut s = caps();
    for (imp, (ns, n)) in m {
        let e = s.cost.entry(imp.clone()).or_default();
        e.tot += ns;
        e.n += n;
        // La fenêtre reçoit la moyenne historique comme point de
        // départ — les mesures réelles la déplaceront ensuite.
        e.seed(*ns / (*n).max(1), *n as usize);
    }
}

/// Impl à essayer : RR tant qu'une n'a pas `PROBE` mesures, sinon
/// l'argmin du coût **fenêtré** (les `W` derniers appels — une
/// impl qui dérive glisse, la moyenne à vie ne fige pas).
fn pick(s: &mut Caps, name: &str) -> Option<String> {
    let n_of = |i: &String| s.cost.get(i).map(|c| c.n).unwrap_or(0);
    let c = s.map.get_mut(name)?;
    if !c.impls.iter().all(|i| n_of(i) >= PROBE) {
        let i = c.impls[c.rr % c.impls.len()].clone();
        c.rr += 1;
        c.calm = 0;
        return Some(i);
    }
    // Convergé : argmin fenêtré — mais un pick forcé tous les
    // `REPROBE` appels re-mesure les perdants (dérive).
    c.calm += 1;
    if c.calm >= REPROBE && c.impls.len() > 1 {
        c.calm = 0;
        let i = c.impls[c.rr % c.impls.len()].clone();
        c.rr += 1;
        return Some(i);
    }
    c.impls
        .iter()
        .min_by_key(|i| s.cost.get(*i).map(|c| c.wavg()).unwrap_or(u64::MAX))
        .cloned()
}
