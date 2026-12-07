//! `jget`/`jset`/`jdel` — accès `o.k`/`o[i]` agnostique pour l'ingest
//! JS. Objet : champ local — `jget` absent → getter JS `get_k` de la
//! classe (sinon défaut), `jset` → setter `set_k` s'il existe sinon
//! champ direct, `jdel` → champ = none. Dict → `get`/insertion
//! `RtKey`/`del`. Liste → index int : `jget` hors-limites → défaut
//! (`undefined`), `jset` au-delà → extension de `none` (`arr[10]=v`
//! JS allonge), `jdel` → trou `none` (longueur conservée). Str →
//! index `jget`. `none` → erreur (`null.x` JS = TypeError
//! attrapable), autres types → défaut sans mutation.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_class::{call_method_named, class_member};
use crate::eval_expr::Ctx;
use crate::value::Value;

pub fn js_prop(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    args: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    // `jadd` = `+` JS (concat/coerce) — pas un accès propriété.
    if name == "jadd" {
        return crate::jsadd::js_add(args, line);
    }
    let (Some(v), Some(k)) = (args.first(), args.get(1)) else {
        return Err(EvalError::new(
            format!("{name}(objet, clé, ..) attendu"),
            line,
        ));
    };
    // args[2] = défaut pour jget, valeur écrite pour jset.
    let def = args.get(2).cloned().unwrap_or(Value::None);
    match v {
        Value::Object(o) => {
            let (class, f) = ctx
                .rt
                .object(*o)
                .ok_or_else(|| EvalError::new("objet inconnu", line))?;
            let key = match k {
                Value::Str(s) => s.clone(),
                other => format!("{other}"),
            };
            if name == "jdel" {
                f.set(&key, Value::None);
                return Ok(Value::None);
            }
            if name == "jset" {
                let m = format!("set_{key}");
                if class_member(ctx, class, &m).is_some() {
                    call_method_named(
                        ctx, env, *o, &m, vec![def.clone()], vec![], line)?;
                } else {
                    f.set(&key, def.clone());
                }
                return Ok(def);
            }
            if let Some(v) = f.get_local(&key) {
                return Ok(v);
            }
            // Propriété calculée JS : méthode `get_k` de la classe.
            let m = format!("get_{key}");
            if class_member(ctx, class, &m).is_some() {
                return call_method_named(
                    ctx, env, *o, &m, vec![], vec![], line);
            }
            Ok(def)
        }
        // `C.m`/`C.x` JS : membres statiques dans l'env de classe
        // (attributs émis `x = e` et méthodes `static` sans self).
        Value::Class(c) => {
            let key = match k {
                Value::Str(s) => s.clone(),
                other => format!("{other}"),
            };
            match name {
                "jget" => Ok(class_member(ctx, *c, &key).unwrap_or(def)),
                "jset" => {
                    if let Some(e) = ctx.rt.class_env(*c) {
                        e.set(&key, def.clone());
                    }
                    Ok(def)
                }
                _ => Ok(Value::None),
            }
        }
        Value::Dict(d) => {
            if name == "jset" {
                let rk = juv_rt::RtKey::of(k)
                    .map_err(|m| EvalError::new(m, line))?;
                d.lock().unwrap().insert(rk, def.clone());
                return Ok(def);
            }
            juv_rt::call_builtin(
                if name == "jget" { "get" } else { "del" },
                args,
            )
            .map_err(|m| EvalError::new(m, line))
        }
        Value::List(l) => {
            let Value::Int(i) = k else {
                return Ok(if name == "jget" { def } else { Value::None });
            };
            let mut items = l.lock().unwrap();
            match name {
                // `delete arr[i]` → trou `none`, longueur conservée.
                "jdel" => {
                    if *i >= 0 && (*i as usize) < items.len() {
                        items[*i as usize] = Value::None;
                    }
                    Ok(Value::None)
                }
                // `arr[i]=v` au-delà → extension de `none` (JS).
                "jset" => {
                    if *i >= 0 {
                        while items.len() < *i as usize {
                            items.push(Value::None);
                        }
                        if *i as usize == items.len() {
                            items.push(def.clone());
                        } else {
                            items[*i as usize] = def.clone();
                        }
                    }
                    Ok(def)
                }
                // `arr[i]` hors-limites/négatif → `undefined`.
                _ => Ok(if *i >= 0 {
                    items.get(*i as usize).cloned().unwrap_or(def)
                } else {
                    def
                }),
            }
        }
        Value::Str(s) if name == "jget" => Ok(match k {
            Value::Int(i) if *i >= 0 => s
                .chars()
                .nth(*i as usize)
                .map(|c| Value::Str(c.to_string()))
                .unwrap_or(def),
            _ => def,
        }),
        // `null.x`/`undefined[i]` JS → TypeError (try/catch).
        Value::None => Err(EvalError::new(
            format!("propriété `{k}` sur none"), line)),
        _ => Ok(def),
    }
}
