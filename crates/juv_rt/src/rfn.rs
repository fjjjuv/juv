//! Builtins front Rust : `rprintln`/`rprint`/`reprintln`/`reprint`
//! (fmt `{}`/`{:..}`/`{N}`/`{nom}`/`{{`/`}}`), `rformat` → Str,
//! `rassert`, `rpanic` (Err), `rdbg`, `runwrap`/`rerr`/`risok`/
//! `riserr` (Option/Result allégés), `rremove` (index ou clé),
//! `rclear`, `rparse` (str → int/float).

use crate::RtValue;
use std::io::Write;

pub fn call(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "rprintln" | "rprint" | "reprintln" | "reprint" => {
            let nl = name.contains('l');
            let err = name.starts_with("re");
            let s = crate::rfn2::fmt_args(args)?;
            if err {
                eprint!("{s}");
                if nl {
                    eprintln!();
                }
                let _ = std::io::stderr().flush();
            } else {
                print!("{s}");
                if nl {
                    println!();
                }
                let _ = std::io::stdout().flush();
            }
            Ok(RtValue::None)
        }
        "rformat" => crate::rfn2::fmt_args(args).map(RtValue::Str),
        "rassert" => match args {
            [c, ..] if c.truthy() => Ok(RtValue::None),
            [_, m, ..] => Err(format!("assertion : {m}")),
            _ => Err("assertion échouée".into()),
        },
        "rpanic" => {
            let m = if args.is_empty() {
                "panic explicite".to_string()
            } else {
                crate::rfn2::fmt_args(args)?
            };
            Err(format!("panic : {m}"))
        }
        "rdbg" => {
            eprintln!("{}", args.first().unwrap_or(&RtValue::None));
            Ok(args.first().cloned().unwrap_or(RtValue::None))
        }
        "runwrap" => match args {
            [RtValue::None] => Err("unwrap sur `None`".into()),
            [RtValue::Dict(d)] => {
                let m = d.lock().unwrap();
                if let Some(v) =
                    m.get(&crate::RtKey::of(&RtValue::Str("_rerr".into()))?)
                {
                    Err(format!("unwrap sur `Err` : {v}"))
                } else {
                    Ok(RtValue::Dict(d.clone()))
                }
            }
            [v] => Ok(v.clone()),
            _ => Err("runwrap attend 1 arg".into()),
        },
        "rerr" => match args {
            [e] => {
                let mut m = std::collections::BTreeMap::new();
                m.insert(crate::RtKey::of(&RtValue::Str("_rerr".into()))?, e.clone());
                Ok(RtValue::dict(m))
            }
            _ => Err("rerr attend 1 arg".into()),
        },
        "risok" => Ok(RtValue::Bool(!crate::rfn2::is_err(args.first()))),
        "riserr" => Ok(RtValue::Bool(crate::rfn2::is_err(args.first()))),
        "rremove" => match args {
            [RtValue::List(l), RtValue::Int(i)] => {
                let mut items = l.lock().unwrap();
                let n = items.len() as i64;
                let j = if *i < 0 { i + n } else { *i };
                if j < 0 || j >= n {
                    Err("rremove : index hors bornes".into())
                } else {
                    Ok(items.remove(j as usize))
                }
            }
            [RtValue::Dict(d), k] => {
                let key = crate::RtKey::of(k)?;
                Ok(d.lock().unwrap().remove(&key).unwrap_or(RtValue::None))
            }
            _ => Err("rremove attend (list, index) ou (dict, clé)".into()),
        },
        "rinsert" => match args {
            [RtValue::List(l), RtValue::Int(i), v] => {
                let mut items = l.lock().unwrap();
                let n = items.len() as i64;
                let j = if *i < 0 { (i + n).max(0) } else { (*i).min(n) };
                items.insert(j as usize, v.clone());
                Ok(RtValue::None)
            }
            [RtValue::Dict(d), k, v] => {
                let key = crate::RtKey::of(k)?;
                d.lock().unwrap().insert(key, v.clone());
                Ok(RtValue::None)
            }
            _ => Err("rinsert attend (list, index, v) ou (dict, k, v)".into()),
        },
        "rclear" => match args {
            [RtValue::List(l)] => {
                l.lock().unwrap().clear();
                Ok(RtValue::None)
            }
            [RtValue::Dict(d)] => {
                d.lock().unwrap().clear();
                Ok(RtValue::None)
            }
            [RtValue::Set(s)] => {
                s.lock().unwrap().clear();
                Ok(RtValue::None)
            }
            [v] => Err(format!("clear sur {}", v.type_name())),
            _ => Err("rclear attend 1 arg".into()),
        },
        "rparse" => match args {
            [RtValue::Str(s)] => {
                let t = s.trim();
                if let Ok(i) = t.parse::<i64>() {
                    Ok(RtValue::Int(i))
                } else if let Ok(f) = t.parse::<f64>() {
                    Ok(RtValue::Float(f))
                } else {
                    Err(format!("`{t}` non analysable"))
                }
            }
            [v] => Ok(v.clone()), // already numeric
            _ => Err("rparse attend 1 arg".into()),
        },
        _ => Err(format!("builtin Rust inconnu : {name}")),
    }
}
