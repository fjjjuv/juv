//! with blocks + attr/index assignment.

use super::*;

/// `with expr [as n]:` — enter()/exit(err) protocol on objects:
/// `enter` (optional) provides the bound value; `exit(err)` is
/// ALWAYS called after the body — truthy = swallows the error.
pub(crate) fn run_with(
    ctx: &Ctx,
    env: &Env,
    expr: NodeId,
    name: &Option<String>,
    body: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, expr)?;
    let class_of = |i: u32| ctx.rt.object(i).map(|(c, _)| c);
    let call_dunder = |i: u32, m: &str, extra: Vec<Value>| {
        let class = class_of(i)?;
        let f = crate::eval_class::class_member(ctx, class, m)?;
        let mut args = vec![Value::Object(i)];
        args.extend(extra);
        Some(call_fn_named(ctx, env, f, args, Vec::new(), line))
    };
    // enter() → its return value is bound to `name` (object else)
    let bound = match v {
        Value::Object(i) => match call_dunder(i, "enter", Vec::new()) {
            Some(r) => r?,
            None => v.clone(),
        },
        _ => v.clone(),
    };
    if let Some(n) = name {
        env.set(n, bound);
    }
    let res = run_block(ctx, env, body);
    // exit(err) — err = raised value or its message, none if OK.
    // `expr?` (propagate) crosses: exit is called but can't
    // swallow the sentinel.
    if let Value::Object(i) = v {
        let real_err = matches!(&res, Err(e) if !e.propagate);
        let err_val = match &res {
            Err(e) if !e.propagate => e
                .payload
                .clone()
                .unwrap_or_else(|| Value::Str(e.msg.clone())),
            _ => Value::None,
        };
        if let Some(r) = call_dunder(i, "exit", vec![err_val]) {
            if r?.truthy() && real_err {
                return Ok(Flow::Normal(Value::None));
            }
        }
    }
    res
}

/// `o.name = v` on values — shared interpreter/VM (E2).
pub(crate) fn attr_set(
    ctx: &Ctx,
    o: Value,
    name: &str,
    v: Value,
    line: u32,
) -> Result<Value, EvalError> {
    match o {
        Value::Object(i) => {
            crate::eval_class::set_field(ctx, i, name, v, line)?;
            Ok(Value::None)
        }
        // `C.attr = v` — attribut de classe partagé
        Value::Class(i) => {
            let c = ctx
                .rt
                .class_env(i)
                .ok_or_else(|| EvalError::new("classe inconnue", line))?;
            c.set(name, v);
            Ok(Value::None)
        }
        other => Err(EvalError::new(
            juv_rt::terr!("{}.x = ...: non-object", "{}.x = ... : non-objet", other.type_name()),
            line,
        )),
    }
}

/// `t[idx] = v` on values — shared interpreter/VM (E2).
pub(crate) fn index_set(
    ctx: &Ctx,
    env: &Env,
    t: Value,
    idx: Value,
    v: Value,
    line: u32,
) -> Result<Value, EvalError> {
    if let Some(r) = crate::dunder::setitem(ctx, env, &t, idx.clone(), v.clone(), line)? {
        return Ok(r);
    }
    match t {
        // `d[k] = v` — key insert/update (before int index)
        Value::Dict(d) => {
            if let Some(r) =
                crate::fobj::set_index(&Value::Dict(d.clone()), &idx, &v, line)
            {
                return r; // handle → __setitem__ distant
            }
            let k = juv_rt::RtKey::of(&idx).map_err(|e| EvalError::new(e, line))?;
            d.lock().unwrap().insert(k, v);
            Ok(Value::None)
        }
        Value::List(l) => {
            let i = match idx {
                Value::Int(i) => i,
                other => {
                    return Err(EvalError::new(
                        juv_rt::terr!("index must be int, not {}", "index doit être int, pas {}", other.type_name()),
                        line,
                    ))
                }
            };
            let mut items = l.lock().unwrap();
            let n = items.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(EvalError::new(juv_rt::terr!("index {i} out of bounds (len {n})", "index {i} hors limites (len {n})"), line));
            }
            items[j as usize] = v;
            Ok(Value::None)
        }
        other => Err(EvalError::new(
            juv_rt::terr!("{} not index-assignable", "{} non assignable par index", other.type_name()),
            line,
        )),
    }
}

