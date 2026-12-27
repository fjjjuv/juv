//! Helpers `obj.m()`/`obj.x` — lookup MRO (`class_member`),
//! instance member (`obj_member`), method call with `self`
//! injecté (`call_method_named`), champ (`set_field`).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn_named;
use crate::value::Value;

/// Member of a class or its bases (linear MRO lookup, local).
pub fn class_member(ctx: &Ctx, mut class: u32, name: &str) -> Option<Value> {
    loop {
        if let Some(v) = ctx.rt.class_env(class).and_then(|c| c.get_local(name)) {
            return Some(v);
        }
        match ctx.rt.class_base(class) {
            Some(b) => class = b,
            None => return None,
        }
    }
}

/// Résout `obj.name` → champ d'abord, membre de classe ensuite.
pub fn obj_member(
    ctx: &Ctx,
    obj_idx: u32,
    name: &str,
    line: u32,
) -> Result<Value, EvalError> {
    let (class, fields) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
    if let Some(v) = fields.get_local(name) {
        return Ok(v);
    }
    class_member(ctx, class, name)
        .ok_or_else(|| EvalError::new(juv_rt::terr!("object has no member '{name}'", "objet sans membre '{name}'"), line))
}

/// `obj.m(args)` → `class.m(obj, args)` (kwargs possible).
pub fn call_method_named(
    ctx: &Ctx,
    env: &Env,
    obj_idx: u32,
    name: &str,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    let (class, _) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
    let f = class_member(ctx, class, name).ok_or_else(|| {
        EvalError::new(format!("méthode '{name}' inconnue"), line)
    })?;
    // `@staticmethod` — pas d'injection de `self`.
    if ctx.rt.fn_index_of_val(&f).is_some_and(|i| ctx.rt.is_static(i)) {
        return call_fn_named(ctx, env, f, args, named, line);
    }
    let mut all = Vec::with_capacity(args.len() + 1);
    all.push(Value::Object(obj_idx));
    all.extend(args);
    call_fn_named(ctx, env, f, all, named, line)
}

/// `isinstance(v, t)` — `t` = classe utilisateur, builtin de
/// type (`int`/`str`/`list`…), ou liste `[int, str]` (any-of).
pub fn isinst(
    ctx: &Ctx,
    v: &Value,
    t: &Value,
    line: u32,
) -> Result<bool, EvalError> {
    Ok(match t {
        Value::Class(c) => match v {
            Value::Object(o) => ctx.rt.is_instance(*o, *c),
            _ => false,
        },
        Value::Builtin(b) => {
            let want = match *b {
                "int" => "int",
                "float" => "float",
                "str" => "str",
                "bool" => "bool",
                "list" => "list",
                "dict" => "dict",
                "set" => "set",
                _ => {
                    return Err(EvalError::new(
                        juv_rt::terr!("isinstance: '{b}' is not a type", "isinstance : '{b}' n'est pas un type"),
                        line,
                    ))
                }
            };
            v.type_name() == want
        }
        Value::List(l) => {
            let mut any = false;
            for t in l.lock().unwrap().iter() {
                if isinst(ctx, v, t, line)? {
                    any = true;
                    break;
                }
            }
            any
        }
        _ => {
            return Err(EvalError::new(
                juv_rt::terr!("isinstance(obj, type) expected", "isinstance(obj, type) attendu"),
                line,
            ))
        }
    })
}

/// `obj.x = v` — writes into the instance's fields.
pub fn set_field(
    ctx: &Ctx,
    obj_idx: u32,
    name: &str,
    v: Value,
    line: u32,
) -> Result<(), EvalError> {
    let (_, fields) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
    fields.set(name, v);
    Ok(())
}
