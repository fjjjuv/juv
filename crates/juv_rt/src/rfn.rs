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
        // `jfmt(v, spec[, conv])` — cible des `f"{x:spec}"`/`{x!r}`
        // (juv_syntax desugar) ; `conv` = `r`/`s`/`a`.
        "jfmt" => match args {
            [v, RtValue::Str(spec)] => {
                crate::rfmt::apply_spec(v, spec).map(RtValue::Str)
            }
            [v, RtValue::Str(spec), RtValue::Str(conv)]
                if conv.is_empty() =>
            {
                crate::rfmt::apply_spec(v, spec).map(RtValue::Str)
            }
            [v, RtValue::Str(spec), RtValue::Str(conv)] => {
                let s = match conv.as_str() {
                    "r" => repr_of(v),
                    "a" => repr_of(v).chars().flat_map(|c| {
                        if c.is_ascii() { vec![c] } else {
                            c.escape_unicode().collect()
                        }
                    }).collect(),
                    _ => v.to_string(),
                };
                crate::rfmt::apply_spec(&RtValue::Str(s), spec)
                    .map(RtValue::Str)
            }
            _ => Err(crate::terr!("jfmt expects (v, spec[, conv])", "jfmt attend (v, spec[, conv])")),
        },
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
            [RtValue::None] => Err(crate::terr!("unwrap on `None`", "unwrap sur `None`")),
            [RtValue::Dict(d)] => {
                let m = d.lock().unwrap();
                if let Some(v) =
                    m.get(&crate::RtKey::of(&RtValue::Str("_rerr".into()))?)
                {
                    Err(crate::terr!("unwrap on `Err`: {v}", "unwrap sur `Err` : {v}"))
                } else {
                    Ok(RtValue::Dict(d.clone()))
                }
            }
            [v] => Ok(v.clone()),
            _ => Err(crate::terr!("runwrap expects 1 arg", "runwrap attend 1 arg")),
        },
        "rerr" => match args {
            [e] => {
                let mut m = std::collections::BTreeMap::new();
                m.insert(crate::RtKey::of(&RtValue::Str("_rerr".into()))?, e.clone());
                Ok(RtValue::dict(m))
            }
            _ => Err(crate::terr!("rerr expects 1 arg", "rerr attend 1 arg")),
        },
        "risok" => Ok(RtValue::Bool(!crate::rfn2::is_err(args.first()))),
        "riserr" => Ok(RtValue::Bool(crate::rfn2::is_err(args.first()))),
        "rremove" => match args {
            [RtValue::List(l), RtValue::Int(i)] => {
                let mut items = l.lock().unwrap();
                let n = items.len() as i64;
                let j = if *i < 0 { i + n } else { *i };
                if j < 0 || j >= n {
                    Err(crate::terr!("rremove: index out of bounds", "rremove : index hors bornes"))
                } else {
                    Ok(items.remove(j as usize))
                }
            }
            [RtValue::Dict(d), k] => {
                let key = crate::RtKey::of(k)?;
                Ok(d.lock().unwrap().remove(&key).unwrap_or(RtValue::None))
            }
            _ => Err(crate::terr!("rremove expects (list, index) or (dict, key)", "rremove attend (list, index) ou (dict, clé)")),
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
            _ => Err(crate::terr!("rinsert expects (list, index, v) or (dict, k, v)", "rinsert attend (list, index, v) ou (dict, k, v)")),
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
            [v] => Err(crate::terr!("clear on {}", "clear sur {}", v.type_name())),
            _ => Err(crate::terr!("rclear expects 1 arg", "rclear attend 1 arg")),
        },
        "rparse" => match args {
            [RtValue::Str(s)] => {
                let t = s.trim();
                if let Ok(i) = t.parse::<i64>() {
                    Ok(RtValue::Int(i))
                } else if let Ok(f) = t.parse::<f64>() {
                    Ok(RtValue::Float(f))
                } else {
                    Err(crate::terr!("`{t}` not parseable", "`{t}` non analysable"))
                }
            }
            [v] => Ok(v.clone()), // already numeric
            _ => Err(crate::terr!("rparse expects 1 arg", "rparse attend 1 arg")),
        },
        _ => Err(crate::terr!("unknown Rust builtin: {name}", "builtin Rust inconnu : {name}")),
    }
}

/// `repr(v)` — `!r` f-string : strings entre quotes, reste tel quel.
fn repr_of(v: &RtValue) -> String {
    match v {
        RtValue::Str(s) => format!("{s:?}"),
        _ => v.to_string(),
    }
}
