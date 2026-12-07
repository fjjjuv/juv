//! Builtins numériques : conversions bases, arrondis, maths.

use crate::RtValue;

pub const NUM_FNS: &[&str] = &[
    "ord", "chr", "hex", "bin", "oct", "round", "floor", "ceil",
    "divmod", "sqrt", "sign",
    "band", "bor", "bxor", "bnot", "shl", "shr", "ushr",
];

fn one<'a>(name: &str, args: &'a [RtValue]) -> Result<&'a RtValue, String> {
    match args {
        [v] => Ok(v),
        _ => Err(format!("{name} attend 1 arg, reçu {}", args.len())),
    }
}

fn int_of(name: &str, v: &RtValue) -> Result<i64, String> {
    match v {
        RtValue::Int(i) => Ok(*i),
        RtValue::Bool(b) => Ok(*b as i64),
        other => Err(format!("{name} attend int, pas {}", other.type_name())),
    }
}

fn float_of(v: &RtValue) -> f64 {
    match v {
        RtValue::Int(i) => *i as f64,
        RtValue::Float(x) => *x,
        _ => 0.0,
    }
}

pub fn call_num(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "ord" => match args {
            [RtValue::Str(s)] if s.chars().count() == 1 => {
                Ok(RtValue::Int(s.chars().next().unwrap() as i64))
            }
            [RtValue::Str(_)] => Err("ord attend un caractère".into()),
            [v] => Err(format!("ord attend str, pas {}", v.type_name())),
            _ => Err(format!("ord attend 1 arg, reçu {}", args.len())),
        },
        "chr" => {
            let i = int_of(name, one(name, args)?)?;
            char::from_u32(i as u32)
                .map(|c| RtValue::Str(c.to_string()))
                .ok_or_else(|| format!("chr: code point {i} invalide"))
        }
        "hex" => Ok(RtValue::Str(format!(
            "{:x}",
            int_of(name, one(name, args)?)?
        ))),
        "bin" => Ok(RtValue::Str(format!(
            "{:b}",
            int_of(name, one(name, args)?)?
        ))),
        "oct" => Ok(RtValue::Str(format!(
            "{:o}",
            int_of(name, one(name, args)?)?
        ))),
        "round" => Ok(RtValue::Float(
            float_of(one(name, args)?).round(),
        )),
        "floor" => Ok(RtValue::Float(
            float_of(one(name, args)?).floor(),
        )),
        "ceil" => Ok(RtValue::Float(
            float_of(one(name, args)?).ceil(),
        )),
        "sqrt" => {
            let x = float_of(one(name, args)?);
            if x < 0.0 {
                Err("sqrt de négatif".into())
            } else {
                Ok(RtValue::Float(x.sqrt()))
            }
        }
        "sign" => Ok(RtValue::Int(
            match one(name, args)? {
                RtValue::Int(i) => i.signum(),
                RtValue::Float(x) => {
                    if *x > 0.0 { 1 } else if *x < 0.0 { -1 } else { 0 }
                }
                other => {
                    return Err(format!(
                        "sign attend nombre, pas {}",
                        other.type_name()
                    ))
                }
            },
        )),
        "divmod" => match args {
            [a, b] => {
                let (x, y) = (int_of(name, a)?, int_of(name, b)?);
                if y == 0 {
                    Err("divmod par zéro".into())
                } else {
                    Ok(RtValue::list(vec![
                        RtValue::Int(x.div_euclid(y)),
                        RtValue::Int(x.rem_euclid(y)),
                    ]))
                }
            }
            _ => Err(format!("divmod attend 2 args, reçu {}", args.len())),
        },
        // `band`/`bor`/`bxor` : ints → bitwise ; sets → inter/
        // union/différence symétrique (répare `&`/`|`/`^` ingestés).
        "band" | "bor" | "bxor" => match args {
            [a, b] => match (a, b) {
                (RtValue::Int(x), RtValue::Int(y)) => Ok(RtValue::Int(
                    match name { "band" => x & y, "bor" => x | y, _ => x ^ y },
                )),
                (RtValue::Set(sa), RtValue::Set(sb)) => {
                    let (sa, sb) = (sa.lock().unwrap(), sb.lock().unwrap());
                    Ok(RtValue::set(match name {
                        "band" => sa.intersection(&sb).cloned().collect(),
                        "bor" => sa.union(&sb).cloned().collect(),
                        _ => sa.symmetric_difference(&sb).cloned().collect(),
                    }))
                }
                _ => Err(format!("{name} attend 2 int ou 2 set")),
            },
            _ => Err(format!("{name} attend 2 args")),
        },
        "bnot" => Ok(RtValue::Int(!int_of(name, one(name, args)?)?)),
        // `shl`/`shr` : décalage i64 mod 64 (comme wasm i64.shl).
        "shl" | "shr" => match args {
            [a, b] => {
                let (x, y) = (int_of(name, a)?, int_of(name, b)?);
                Ok(RtValue::Int(if name == "shl" {
                    x.wrapping_shl(y as u32)
                } else {
                    x.wrapping_shr(y as u32)
                }))
            }
            _ => Err(format!("{name} attend 2 args")),
        },
        // `ushr` = `>>>` JS : décalage logique sur u32 (≥ 0).
        "ushr" => match args {
            [a, b] => Ok(RtValue::Int(
                ((int_of(name, a)? as u32) >> (int_of(name, b)? & 31)) as i64,
            )),
            _ => Err("ushr attend 2 args".into()),
        },
        _ => Err(format!("num inconnu: {name}")),
    }
}
