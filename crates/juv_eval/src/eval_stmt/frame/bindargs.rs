//! Argument binding in the call scope: positionals → params,
//! named → params or `**kw`, defaults, `*rest`.

use super::*;

pub(super) fn bind(
    ctx: &Ctx,
    scope: &Env,
    fd: &FnDef,
    cur_args: &[Value],
    cur_named: &[(String, Value)],
    line: u32,
) -> Result<(), EvalError> {
    let mut bound = vec![false; fd.params.len()];
    // Arity: [n_req, n_params] — historic message format.
    let n_req = fd
        .defaults
        .iter()
        .position(|d| d.is_some())
        .unwrap_or(fd.params.len());
    let arity_err = |got: usize| {
        EvalError::new(
            juv_rt::terr!(
        "'{}' expects {}..{} args, got {}", "'{}' attend {}..{} args, reçu {}",
        fd.name,
        n_req,
        fd.params.len(),
        got
            ),
            line,
        )
    };
    // 1) Positionals → params[0..], excess → *rest.
    let mut rest: Vec<Value> = Vec::new();
    for (ai, a) in cur_args.iter().enumerate() {
        if ai < fd.params.len() {
            scope.set(&fd.params[ai], a.clone());
            bound[ai] = true;
        } else if fd.star.is_some() {
            rest.push(a.clone());
        } else {
            return Err(arity_err(cur_args.len()));
        }
    }
    // 2) Named → same-named unbound param;
    // unknowns → `**kw` (dict) if the fn declares it.
    let mut kw_extra: Vec<(String, Value)> = Vec::new();
    for (n, v) in cur_named {
        match fd.params.iter().position(|p| p == n) {
            Some(idx) if bound[idx] => {
        return Err(EvalError::new(
            juv_rt::terr!("'{n}' already passed to '{}'", "'{n}' déjà passé à '{}'", fd.name),
            line,
        ));
            }
            Some(idx) => {
        scope.set(&fd.params[idx], v.clone());
        bound[idx] = true;
            }
            None if fd.kw.is_some() => {
        kw_extra.push((n.clone(), v.clone()));
            }
            None => {
        return Err(EvalError::new(
            juv_rt::terr!("unknown parameter '{n}' of '{}'", "paramètre '{n}' inconnu de '{}'", fd.name),
            line,
        ));
            }
        }
    }
    // 3) Omitted params → default evaluated in scope (may
    // reference already-bound params: `def f(a, b=a)`).
    for (i, def) in fd.defaults.iter().enumerate() {
        if !bound[i] {
            match def {
        Some(d) => {
            scope.set(&fd.params[i], eval_expr(ctx, &scope, *d)?);
            bound[i] = true;
        }
        None => {
            return Err(arity_err(bound.iter().filter(|b| **b).count()));
        }
            }
        }
    }
    // 4) `*rest` — always bound (empty list if nothing extra).
    if let Some(s) = &fd.star {
        scope.set(s, Value::list(rest));
    }
    // 5) `**kw` — dict of extra kwargs (empty by default).
    if let Some(k) = &fd.kw {
        let mut m = std::collections::BTreeMap::new();
        for (n, v) in kw_extra {
            m.insert(juv_rt::RtKey::Str(n), v);
        }
        scope.set(k, Value::dict(m));
    }
    Ok(())
}
