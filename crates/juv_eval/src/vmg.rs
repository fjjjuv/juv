//! Inline cache de `LoadG` (bras de la boucle `vm.rs`) — les
//! résolutions de globales vers `Func`/`Closure` sont mémoïsées
//! par nom dans `Compiled.ic_*`, validées par la génération
//! `VGEN` (bumpée à chaque écriture de variable — `env.rs`) et
//! armées uniquement quand `cenv` EST `Compiled.home` (les
//! closures appelées sous un `cap` différent restent exactes).

use crate::env::{vgen, Env};
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{err, Compiled, Fr};
use std::sync::atomic::Ordering;

/// `LoadG(n)` : cache chaud (2 loads atomiques + ptr_eq) quand la
/// globale est une fn — sinon lookup chaîné puis armement.
pub(super) fn loadg(
    ctx: &Ctx,
    cenv: &Env,
    c: &Compiled,
    i: usize,
    fr: &mut Fr,
    line: u32,
) -> Result<(), EvalError> {
    let g = c.ic_gen[i].load(Ordering::Acquire);
    if g != 0 && g == vgen() && cenv.same_env(&c.home) {
        let p = c.ic_val[i].load(Ordering::Relaxed);
        let v = match p >> 32 {
            1 => Value::Func(p as u32),
            _ => Value::Closure(p as u32),
        };
        fr.push(v);
        return Ok(());
    }
    let nm = &c.names[i];
    let g0 = vgen();
    let x = cenv
        .get(nm)
        .or_else(|| ctx.resolve.get(nm).cloned())
        .ok_or_else(|| err(format!("nom inconnu '{nm}'"), line))?;
    // Arme le cache sous `home` seulement ; `g0` relu AVANT le
    // lookup → une écriture concurrente invalide d'office.
    if cenv.same_env(&c.home) {
        let p = match &x {
            Value::Func(i) => 1u64 << 32 | *i as u64,
            Value::Closure(ci) => 2u64 << 32 | *ci as u64,
            _ => 0,
        };
        if p != 0 {
            c.ic_val[i].store(p, Ordering::Relaxed);
            c.ic_gen[i].store(g0, Ordering::Release);
        }
    }
    fr.push(x);
    Ok(())
}
