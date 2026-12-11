//! I-4 PPS v0.5 — Semantic Bridge Protocol: calls by
//! capability, selection by **measured** cost.
//! `tri = capable("tri", 1, ["python:heapq.nlargest", "node:lodash.sortBy",
//! "c:sort.dll:sort_i64:int")])` registers ALL available
//! implementations, then `call_cap` re-resolves hot on each call:
//! round-robin until an impl has `PROBE` samples, then
//! argmin of real average cost (measured CPU ns — locality is
//! capturée : subprocess ≫ dll in-process ≫ fn Juv).

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Samples before an impl counts as "measured" (below this,
/// round-robin d'exploration — l'ε-greedy du dispatch).
const PROBE: u64 = 2;
/// Periodic re-probe post-convergence (1 forced pick every
/// `REPROBE` converged calls — measured cost can drift).
const REPROBE: u64 = 64;

struct Cap {
    /// (impl_name, explicit locality) — the spec's class (`c:`=1,
    /// `wasm:`=2, managed=3, script=4) weights the windowed cost: a
    /// far impl only wins if its measured cost beats the
    /// facteur de localité.
    impls: Vec<(String, u64)>,
    rr: usize,
    /// converged picks in a row — at `REPROBE` a
    /// re-probe is forced (drift: a subprocess heating up, a dll
    /// degrading — a frozen argmin must not become dogma).
    calm: u64,
}

/// `cap` → bound impls + RR cursor; `impl` → windowed cost.
#[derive(Default)]
pub(crate) struct Caps {
    map: HashMap<String, Cap>,
    /// impl → windowed cost (pub(crate): `capsw` reads/seeds it).
    pub cost: HashMap<String, crate::capsw::Cw>,
}

static CAPS: OnceLock<Mutex<Caps>> = OnceLock::new();

pub(crate) fn caps() -> MutexGuard<'static, Caps> {
    CAPS.get_or_init(|| Mutex::new(Caps::default()))
        .lock()
        .unwrap()
}

/// `capable(cap, arity, specs)` → `Builtin(cap)` bound to ALL
/// available impls (measured cost decides at call time, not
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
            juv_rt::terr!("capable '{cap}': no implementation available", "capable '{cap}' : aucune implémentation disponible"),
            line,
        ));
    }
    caps().map.insert(cap.to_string(), Cap { impls, rr: 0, calm: 0 });
    crate::foreign::ext_mark();
    let leaked: &'static str = Box::leak(cap.to_string().into_boxed_str());
    env.set(cap, Value::Builtin(leaked));
    Ok(Value::Builtin(leaked))
}

/// `Some(..)` if `name` is a bound capability → hot
/// re-resolution: picks the cheapest **measured** impl (RR
/// exploration while unmeasured), times the call, accumulates cost.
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

/// Impl to try: RR while one lacks `PROBE` measures, else
/// argmin of **windowed** cost (the last `W` calls — a
/// drifting impl slides; the lifetime average doesn't freeze it).
fn pick(s: &mut Caps, name: &str) -> Option<String> {
    let n_of = |i: &String| s.cost.get(i).map(|c| c.n).unwrap_or(0);
    let c = s.map.get_mut(name)?;
    if !c.impls.iter().all(|(i, _)| n_of(i) >= PROBE) {
        let i = c.impls[c.rr % c.impls.len()].0.clone();
        c.rr += 1;
        c.calm = 0;
        return Some(i);
    }
    // Converged: windowed argmin — but a forced pick every
    // `REPROBE` calls re-measures the losers (drift).
    c.calm += 1;
    if c.calm >= REPROBE && c.impls.len() > 1 {
        c.calm = 0;
        let i = c.impls[c.rr % c.impls.len()].0.clone();
        c.rr += 1;
        return Some(i);
    }
    c.impls
        .iter()
        .min_by_key(|(i, loc)| {
            s.cost
                .get(i)
                .map(|c| c.wavg().saturating_mul(*loc))
                .unwrap_or(u64::MAX)
        })
        .map(|(i, _)| i.clone())
}
