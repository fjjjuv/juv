//! display_value + small arg helpers.

use super::*;

pub(crate) fn display_value(
    ctx: &Ctx,
    env: &Env,
    v: &Value,
    line: u32,
) -> Result<String, EvalError> {
    if let Value::Object(i) = v {
        let (class, _) = ctx
            .rt
            .object(*i)
            .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
        if let Some(f) = crate::eval_class::class_member(ctx, class, "str") {
            let r = call_fn(ctx, env, f, vec![v.clone()], line)?;
            return Ok(match r {
                Value::Str(s) => s,
                other => format!("{other}"),
            });
        }
        let n = ctx.rt.class_name(class).unwrap_or_else(|| "object".into());
        return Ok(format!("<{n}>"));
    }
    Ok(format!("{v}"))
}

pub(crate) fn one_arg(name: &str, args: &[Value], line: u32) -> Result<Value, EvalError> {
    match args {
        [v] => Ok(v.clone()),
        _ => Err(EvalError::new(
            juv_rt::terr!("{name} expects 1 arg, got {}", "{name} attend 1 arg, reçu {}", args.len()),
            line,
        )),
    }
}

pub(crate) fn two_args(
    name: &str,
    args: &[Value],
    line: u32,
) -> Result<(Value, Value), EvalError> {
    match args {
        [a, b] => Ok((a.clone(), b.clone())),
        _ => Err(EvalError::new(
            juv_rt::terr!("{name} expects 2 args, got {}", "{name} attend 2 args, reçu {}", args.len()),
            line,
        )),
    }
}
