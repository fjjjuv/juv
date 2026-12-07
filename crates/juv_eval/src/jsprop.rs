//! `jget`/`jdel` — accès `o.k` agnostique pour l'ingest JS :
//! dict → `get`/`del` natif, objet → champ local (absent →
//! none/défaut, sans chercher les méthodes), autre → défaut
//! (propriété sur primitif → `undefined` → none). `jdel` sur
//! objet → champ = none (supprimé → `undefined`).

use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;

pub fn js_prop(
    ctx: &Ctx,
    name: &str,
    args: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    let (Some(v), Some(Value::Str(k))) = (args.first(), args.get(1))
    else {
        return Err(EvalError::new(
            format!("{name}(objet, \"k\", ..) attendu"),
            line,
        ));
    };
    let def = args.get(2).cloned().unwrap_or(Value::None);
    match v {
        Value::Object(o) => {
            let (_, f) = ctx
                .rt
                .object(*o)
                .ok_or_else(|| EvalError::new("objet inconnu", line))?;
            Ok(if name == "jdel" {
                f.set(k, Value::None);
                Value::None
            } else {
                f.get_local(k).unwrap_or(def)
            })
        }
        Value::Dict(_) => juv_rt::call_builtin(
            if name == "jget" { "get" } else { "del" },
            args,
        )
        .map_err(|m| EvalError::new(m, line)),
        // `null.x`/`undefined.x` JS → TypeError (try/catch).
        Value::None => Err(EvalError::new(
            format!("propriété `{k}` sur none"), line)),
        _ => Ok(def),
    }
}
