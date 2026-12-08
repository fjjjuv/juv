//! Bras `Call`/`TCall` de la boucle VM (`vm.rs`) — résolution de
//! la cible (`Func`/`Closure(BoundFn)` → fn compilée + son home)
//! puis chaînage de frame sur la pile partagée (zéro alloc) ou
//! réutilisation en place pour l'appel terminal (TCO réelle).

use crate::closures::ClosureBody;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;
use crate::vm::{compiled, err, Compiled, Fr};

/// `Func(i)`/`Closure(BoundFn i)` → (index fn, env capturé
/// éventuel). `cap` = env de DÉFINITION de la closure — peut
/// différer de `Compiled.home` (def imbriqué appelé ailleurs).
fn tgt(ctx: &Ctx, v: &[Value], fpos: usize) -> Option<(u32, Option<Env>)> {
    match v.get(fpos) {
        Some(&Value::Func(i)) => Some((i, None)),
        Some(&Value::Closure(ci)) => match ctx.rt.closure_body(ci) {
            Some((ClosureBody::BoundFn(j), cap)) => Some((j, Some(cap))),
            _ => None,
        },
        _ => None,
    }
}

/// Issue de `Call` : `Push` = cible compilée — l'appelant empile
/// l'état de la frame courante et saute (flatten call : une seule
/// boucle de dispatch, pas de récursion Rust par appel) ; `Done` =
/// l'appel a été résolu ici (builtin rapide ou `call_fn`).
pub(super) enum Ck {
    Push(&'static Compiled, Env, usize),
    Done,
}

/// `Call(n)` — chemin chaud : cible compilée → `Ck::Push` (les args
/// sont déjà contigus — la frame appelée démarre au-dessus de la
/// cible `fpos+1`, dépilée au retour par `truncate(fpos)`) ; sinon
/// `call_fn` (machinerie complète interpréteur).
pub(super) fn call(
    ctx: &Ctx,
    env: &Env,
    fr: &mut Fr,
    n: usize,
    line: u32,
) -> Result<Ck, EvalError> {
    let fpos = fr.v.len() - n - 1;
    // Builtin pur : args en place (slice — zéro alloc), chaîne de
    // nom-interceptions sautée (foreign/hof/capable/shm/…).
    if let Some(&Value::Builtin(nm)) = fr.v.get(fpos) {
        if crate::vmg::fast_builtin(nm, n, &fr.v[fpos + 1..]) {
            let x = juv_rt::call_builtin(nm, &fr.v[fpos + 1..])
                .map_err(|m| err(m, line))?;
            fr.v.truncate(fpos);
            fr.push(x);
            return Ok(Ck::Done);
        }
    }
    if let Some((i, cap)) = tgt(ctx, fr.v, fpos) {
        // `env` n'est qu'un indice de compile (home_of résolu dedans,
        // cache par index). `c2.home` = env de définition. Cible
        // dans la carte cristal → chemin complet (déopt à honorer).
        let no_crys = !crate::traces::crystal_on()
            || !crate::traces::crystal_known(&ctx.fns[i as usize].name);
        if no_crys {
            if let Some(c2) = compiled(ctx, i, env)
                .filter(|c2| n <= c2.nslots as usize)
            {
                let b2 = fpos + 1;
                fr.v.resize(b2 + c2.nslots as usize, Value::None);
                // Fenêtre registres de la callee à zéro (les tags
                // d'une frame morte à ces adresses sont du poison).
                let e2 = b2 + c2.nslots as usize;
                if fr.regs.len() < e2 {
                    fr.regs.resize(e2, crate::vmty::TSlot::Z);
                }
                fr.regs[b2..e2].fill(crate::vmty::TSlot::Z);
                let fe = cap.unwrap_or_else(|| c2.home.clone());
                return Ok(Ck::Push(c2, fe, fpos));
            }
        }
    }
    let argv = fr.drain(n);
    let f = fr.pop();
    fr.push(call_fn(ctx, env, f, argv, line)?);
    Ok(Ck::Done)
}

/// Issue de `TCall` : `Tail` = la frame a été réutilisée (code +
/// env à substituer), `Ret` = chemin lent — `v` est la valeur de
/// retour de la fn courante.
pub(super) enum Tc {
    Tail(&'static Compiled, Env),
    Ret(Value),
}

/// `TCall(n)` — appel terminal : la frame est RÉUTILISÉE (args →
/// nouvelles locals ; `cur`/`cenv` échangés par l'appelant après
/// le match — le scrutinee emprunte `cur`).
pub(super) fn tcall(
    ctx: &Ctx,
    env: &Env,
    fr: &mut Fr,
    n: usize,
    base: usize,
    line: u32,
) -> Result<Tc, EvalError> {
    let fpos = fr.v.len() - n - 1;
    if let Some((i, cap)) = tgt(ctx, fr.v, fpos) {
        // Cible dans la carte cristal → `call_fn` (déopt à honorer).
        let no_crys = !crate::traces::crystal_on()
            || !crate::traces::crystal_known(&ctx.fns[i as usize].name);
        let c2 = if no_crys {
            compiled(ctx, i, env).filter(|c2| n <= c2.nslots as usize)
        } else {
            None
        };
        if let Some(c2) = c2 {
            let fenv = cap.unwrap_or_else(|| c2.home.clone());
            // Zéro-copie : les args sont déplacés en place vers
            // les slots de la frame réutilisée (zéro alloc).
            for k in 0..n {
                fr.v[base + k] =
                    std::mem::replace(&mut fr.v[fpos + 1 + k], Value::None);
            }
            fr.v.truncate(base + n);
            fr.v.resize(base + c2.nslots as usize, Value::None);
            fr.top = base + c2.nslots as usize;
            // Frame réutilisée : registres de la fenêtre réinitialisés.
            fr.regs.truncate(base);
            fr.regs.resize(fr.top, crate::vmty::TSlot::Z);
            fr.iters.clear();
            return Ok(Tc::Tail(c2, fenv)); // frame réutilisée
        }
    }
    let argv = fr.drain(n);
    let f = fr.pop();
    call_fn(ctx, env, f, argv, line).map(Tc::Ret)
}
