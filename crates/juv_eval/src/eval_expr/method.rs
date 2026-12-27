//! Attribute access and method calls (objects, classes, builtins).

use super::*;
use super::call::eval_args;

/// `o.name` on value — shared interpreter/VM (E2).
pub(crate) fn attr_val(
    ctx: &Ctx,
    o: Value,
    name: &str,
    line: u32,
) -> Result<Value, EvalError> {
    match o {
        Value::Module(i) => ctx
            .rt
            .env_of(i)
            .and_then(|m| m.get(name))
            .ok_or_else(|| err(&juv_rt::terr!("module has no member '{name}'", "module sans membre '{name}'"), line)),
        Value::Object(i) => crate::eval_class::obj_member(ctx, i, name, line),
        Value::Class(i) => ctx
            .rt
            .class_env(i)
            .and_then(|c| c.get_local(name))
            .ok_or_else(|| err(&juv_rt::terr!("class has no member '{name}'", "classe sans membre '{name}'"), line)),
        other => crate::fobj::attr_get(&other, name, line).unwrap_or_else(|| {
            Err(err(
                &juv_rt::terr!("attribute on non-module ({})", "attribut sur non-module ({})", other.type_name()),
                line,
            ))
        }),
    }
}

/// `e.name(args)` — module → called member; else `name(e, ...)` sugar.
pub(crate) fn eval_method_call(
    ctx: &Ctx,
    env: &Env,
    obj: NodeId,
    name: &str,
    args: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    let o = eval_expr(ctx, env, obj)?;
    let (vals, named) = eval_args(ctx, env, args)?;
    method_val(ctx, env, o, name, vals, named, line)
}

/// `o.name(vals, named)` on values — shared interpreter/VM.
pub(crate) fn method_val(
    ctx: &Ctx,
    env: &Env,
    o: Value,
    name: &str,
    vals: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    if let Value::Module(i) = o {
        // `lib.f(args)` — direct call of the module member
        let f = ctx
            .rt
            .env_of(i)
            .and_then(|m| m.get(name))
            .ok_or_else(|| {
                let e = err(&juv_rt::terr!("module has no member '{name}'", "module sans membre '{name}'"), line);
                let cands = ctx.rt.env_of(i).map(|m| m.names()).unwrap_or_default();
                crate::suggest::hint(e, name, cands)
            })?;
        return crate::eval_stmt::call_fn_named(ctx, env, f, vals, named, line);
    }
    if let Value::Object(i) = o {
        // `obj.m(args)` → `classe.m(obj, args)` — méthode liée
        return crate::eval_class::call_method_named(
            ctx, env, i, name, vals, named, line,
        );
    }
    if let Value::Class(i) = o {
        // `C.m(self, args)` — méthode NON liée (idiome "super" :
        // `Animal.init(self, x)` in `Dog.init`)
        let f = crate::eval_class::class_member(ctx, i, name).ok_or_else(|| {
            err(&juv_rt::terr!("class has no method '{name}'", "classe sans méthode '{name}'"), line)
        })?;
        return crate::eval_stmt::call_fn_named(ctx, env, f, vals, named, line);
    }
    if let Some(r) = crate::fobj::call_method(&o, name, &vals, &named, line) {
        return r; // remote handle → worker call (kwargs included)
    }
    // `xs.reverse()` — en place comme Python ; le builtin `reverse`
    // (pur, renvoie une copie) reste inchangé pour `reverse(xs)`.
    if name == "reverse" {
        if let Value::List(l) = &o {
            if !vals.is_empty() {
                return Err(err(&juv_rt::terr!("reverse() takes no arguments", "reverse() sans argument"), line));
            }
            l.lock().unwrap().reverse();
            return Ok(Value::None);
        }
    }
    if !named.is_empty() {
        return Err(err(&juv_rt::terr!("kwargs on desugared method '{name}'", "kwargs sur la méthode-desucrée '{name}'"), line));
    }
    // Sucre méthode : `xs.push(1)` → `push(xs, 1)`
    let mut all = Vec::with_capacity(vals.len() + 1);
    all.push(o);
    all.extend(vals);
    let f = ctx
        .resolve
        .get(name)
        .cloned()
        .or_else(|| env.get(name))
        .ok_or_else(|| {
            let e = err(&juv_rt::terr!("unknown method/function '{name}'", "méthode/fonction '{name}' inconnue"), line);
            crate::suggest::hint(e, name, crate::suggest::candidates(ctx, env))
        })?;
    call_fn(ctx, env, f, all, line)
}

