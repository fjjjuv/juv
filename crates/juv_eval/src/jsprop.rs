//! `jget`/`jdel` — accès `o.k`/`o[i]` agnostique pour l'ingest
//! JS : dict → `get`/`del`, objet → champ local (absent →
//! none/défaut, sans chercher les méthodes), liste/str → index
//! int (hors-limites → défaut = `undefined` JS), autre → défaut,
//! none → erreur (`null.x` JS = TypeError attrapable). `jdel`
//! sur objet → champ = none ; liste/dict → `del` natif.

use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;

pub fn js_prop(
    ctx: &Ctx,
    name: &str,
    args: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    let (Some(v), Some(k)) = (args.first(), args.get(1)) else {
        return Err(EvalError::new(
            format!("{name}(objet, clé, ..) attendu"),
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
            let key = match k {
                Value::Str(s) => s.clone(),
                other => format!("{other}"),
            };
            Ok(if name == "jdel" {
                f.set(&key, Value::None);
                Value::None
            } else {
                f.get_local(&key).unwrap_or(def)
            })
        }
        Value::Dict(_) => juv_rt::call_builtin(
            if name == "jget" { "get" } else { "del" },
            args,
        )
        .map_err(|m| EvalError::new(m, line)),
        Value::List(l) => {
            if name == "jdel" {
                // `delete arr[i]` JS → trou (undefined), longueur
                // conservée — écrit `none`, ne retire pas.
                if let Value::Int(i) = k {
                    let mut v = l.lock().unwrap();
                    if *i >= 0 && (*i as usize) < v.len() {
                        v[*i as usize] = Value::None;
                    }
                }
                return Ok(Value::None);
            }
            Ok(match k {
                // `arr[i]` hors-limites → `undefined` (défaut), pas
                // d'erreur ; index négatif idem (JS ≠ Python).
                Value::Int(i) if *i >= 0 => l
                    .lock()
                    .unwrap()
                    .get(*i as usize)
                    .cloned()
                    .unwrap_or(def.clone()),
                _ => def,
            })
        }
        Value::Str(s) if name == "jget" => Ok(match k {
            Value::Int(i) if *i >= 0 => s
                .chars()
                .nth(*i as usize)
                .map(|c| Value::Str(c.to_string()))
                .unwrap_or(def.clone()),
            _ => def,
        }),
        // `null.x`/`undefined[i]` JS → TypeError (try/catch).
        Value::None => Err(EvalError::new(
            format!("propriété `{k}` sur none"), line)),
        _ => Ok(def),
    }
}
