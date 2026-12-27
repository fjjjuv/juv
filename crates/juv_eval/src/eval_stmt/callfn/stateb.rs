//! Runtime-state builtins — `getattr`/`isinstance`/`type`/`str`/`print`
//! need ctx/env; everything else falls through to the generic table.

use super::*;

pub(crate) fn call(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
            match name {
                "getattr" | "setattr" | "hasattr" => {
                    let (Some(Value::Object(o)), Some(Value::Str(n))) =
                        (args.first(), args.get(1))
                    else {
                        return Err(EvalError::new(
                            juv_rt::terr!("{name}(object, \"name\", ..) expected", "{name}(objet, \"nom\", ..) attendu"),
                            line,
                        ));
                    };
                    let (class, fields) = ctx
                        .rt
                        .object(*o)
                        .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
                    match name {
                        "hasattr" => {
                            return Ok(Value::Bool(
                                fields.get_local(n).is_some()
                                    || crate::eval_class::class_member(
                                        ctx, class, n,
                                    )
                                    .is_some(),
                            ))
                        }
                        "setattr" => {
                            let v = args.get(2).cloned().ok_or_else(|| {
                                EvalError::new(juv_rt::terr!("setattr expects 3 args", "setattr attend 3 args"), line)
                            })?;
                            fields.set(n, v);
                            return Ok(Value::None);
                        }
                        _ => {
                            return crate::eval_class::obj_member(
                                ctx, *o, n, line,
                            );
                        }
                    }
                }
                "isinstance" => {
                    let (v, c) = two_args(name, &args, line)?;
                    return match (v, c) {
                        (Value::Object(o), Value::Class(c)) => {
                            Ok(Value::Bool(ctx.rt.is_instance(o, c)))
                        }
                        (_, Value::Class(_)) => Ok(Value::Bool(false)),
                        _ => Err(EvalError::new(
                            juv_rt::terr!("isinstance(obj, Class) expected", "isinstance(obj, Classe) attendu"),
                            line,
                        )),
                    };
                }
                "type" => {
                    let v = one_arg(name, &args, line)?;
                    return Ok(match v {
                        Value::Object(o) => ctx
                            .rt
                            .object(o)
                            .map(|(c, _)| Value::Class(c))
                            .unwrap_or(Value::None),
                        other => Value::Str(other.type_name().into()),
                    });
                }
                // Dunder `str` : `def str(self)` personnalise l'affichage
                "str" | "print" => {
                    let has_obj = args.iter().any(|a| matches!(a, Value::Object(_)));
                    if has_obj {
                        let mut out = Vec::with_capacity(args.len());
                        for a in &args {
                            out.push(display_value(ctx, env, a, line)?);
                        }
                        return Ok(match name {
                            "str" => {
                                if let [v] = out.as_slice() {
                                    Value::Str(v.clone())
                                } else {
                                    return Err(EvalError::new(
                                        juv_rt::terr!("str expects 1 arg", "str attend 1 arg"),
                                        line,
                                    ));
                                }
                            }
                            _ => {
                                println!("{}", out.join(" "));
                                Value::None
                            }
                        });
                    }
                }
                _ => {}
            }
            if let Some(v) =
                crate::dunder2::builtin(ctx, env, name, &args, line, None)?
            {
                return Ok(v);
            }
            call_builtin(name, &args).map_err(|m| EvalError::new(m, line))
        }
