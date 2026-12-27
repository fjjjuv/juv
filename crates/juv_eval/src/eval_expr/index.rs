//! `obj[idx]` indexing — fast paths then `RtKey` generic lookup.

use super::*;

/// `l[i]` — lists and strings; negative indices Python-style.
pub(crate) fn eval_index(
    ctx: &Ctx,
    env: &Env,
    obj: NodeId,
    index: NodeId,
    line: u32,
) -> Result<Value, EvalError> {
    let target = eval_expr(ctx, env, obj)?;
    let idx = eval_expr(ctx, env, index)?;
    if let Some(v) = crate::dunder::getitem(ctx, env, &target, idx.clone(), line)? {
        return Ok(v);
    }
    index_val(target, idx, line)
}

/// `obj[idx]` on values — shared interpreter/VM (E2).
pub(crate) fn index_val(
    target: Value,
    idx: Value,
    line: u32,
) -> Result<Value, EvalError> {
    // `d[k]` — dict access by hashable key (before int index)
    if let Value::Dict(d) = &target {
        if let Some(r) = crate::fobj::index(&target, &idx, line) {
            return r; // remote object → __getitem__ on the worker
        }
        let k = juv_rt::RtKey::of(&idx).map_err(|e| err(&e, line))?;
        return d
            .lock()
            .unwrap()
            .get(&k)
            .cloned()
            .ok_or_else(|| err(&juv_rt::terr!("key '{k}' not found", "clé '{k}' absente"), line));
    }
    let i = match idx {
        Value::Int(i) => i,
        other => {
            return Err(err(&juv_rt::terr!("index must be int, not {}", "index doit être int, pas {}", other.type_name()), line))
        }
    };
    match target {
        Value::List(l) => {
            let items = l.lock().unwrap();
            let n = items.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(err(&juv_rt::terr!("index {i} out of bounds (len {n})", "index {i} hors limites (len {n})"), line));
            }
            Ok(items[j as usize].clone())
        }
        Value::Str(s) => {
            let chars: Vec<char> = s.chars().collect();
            let n = chars.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(err(&juv_rt::terr!("index {i} out of bounds", "index {i} hors limites"), line));
            }
            Ok(Value::Str(chars[j as usize].to_string()))
        }
        other => Err(err(&juv_rt::terr!("{} not indexable", "{} non indexable", other.type_name()), line)),
    }
}

