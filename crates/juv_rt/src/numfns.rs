//! Builtins numériques : conversions bases, arrondis, maths.

use crate::RtValue;

pub const NUM_FNS: &[&str] = &[
    "ord", "chr", "hex", "bin", "oct", "floor", "ceil",
    "divmod", "sqrt", "sign",
    "band", "bor", "bxor", "bnot", "shl", "shr", "ushr",
];

fn one<'a>(name: &str, args: &'a [RtValue]) -> Result<&'a RtValue, String> {
    match args {
        [v] => Ok(v),
        _ => Err(crate::terr!("{name} expects 1 arg, got {}", "{name} attend 1 arg, reçu {}", args.len())),
    }
}

fn int_of(name: &str, v: &RtValue) -> Result<i64, String> {
    match v {
        RtValue::Int(i) => Ok(*i),
        RtValue::Bool(b) => Ok(*b as i64),
        other => Err(crate::terr!("{name} expects int, not {}", "{name} attend int, pas {}", other.type_name())),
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
            [RtValue::Str(_)] => Err(crate::terr!("ord expects a character", "ord attend un caractère")),
            [v] => Err(crate::terr!("ord expects str, not {}", "ord attend str, pas {}", v.type_name())),
            _ => Err(crate::terr!("ord expects 1 arg, got {}", "ord attend 1 arg, reçu {}", args.len())),
        },
        "chr" => {
            let i = int_of(name, one(name, args)?)?;
            char::from_u32(i as u32)
                .map(|c| RtValue::Str(c.to_string()))
                .ok_or_else(|| crate::terr!("chr: invalid code point {i}", "chr: code point {i} invalide"))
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
        // `round` → numfns2 (`round(x, n)` 2-arg Python).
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
                    return Err(crate::terr!(
                        "sign expects number, not {}", "sign attend nombre, pas {}",
                        other.type_name()
                    ))
                }
            },
        )),
        "divmod" => match args {
            [a, b] => {
                let (x, y) = (int_of(name, a)?, int_of(name, b)?);
                if y == 0 {
                    return Err(crate::terr!("divmod by zero", "divmod par zéro"));
                }
                match (x.checked_div(y), x.checked_rem(y)) {
                    (Some(q), Some(r)) => {
                        // Python: quotient plancher + reste au
                        // signe du diviseur (a == q*b + r).
                        let (q, r) = if r != 0 && (r < 0) != (y < 0) {
                            (q - 1, r + y)
                        } else {
                            (q, r)
                        };
                        Ok(RtValue::list(vec![RtValue::Int(q), RtValue::Int(r)]))
                    }
                    _ => Err(crate::terr!("divmod overflow", "divmod : débordement")),
                }
            }
            _ => Err(crate::terr!("divmod expects 2 args, got {}", "divmod attend 2 args, reçu {}", args.len())),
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
                _ => Err(crate::terr!("{name} expects 2 int or 2 set", "{name} attend 2 int ou 2 set")),
            },
            _ => Err(crate::terr!("{name} expects 2 args", "{name} attend 2 args")),
        },
        "bnot" => Ok(RtValue::Int(!int_of(name, one(name, args)?)?)),
        // `shl`/`shr`: i64 shift mod 64 (like wasm i64.shl).
        "shl" | "shr" => match args {
            [a, b] => {
                let (x, y) = (int_of(name, a)?, int_of(name, b)?);
                Ok(RtValue::Int(if name == "shl" {
                    x.wrapping_shl(y as u32)
                } else {
                    x.wrapping_shr(y as u32)
                }))
            }
            _ => Err(crate::terr!("{name} expects 2 args", "{name} attend 2 args")),
        },
        // `ushr` = JS `>>>`: logical shift on u32 (≥ 0).
        "ushr" => match args {
            [a, b] => Ok(RtValue::Int(
                ((int_of(name, a)? as u32) >> (int_of(name, b)? & 31)) as i64,
            )),
            _ => Err(crate::terr!("ushr expects 2 args", "ushr attend 2 args")),
        },
        _ => Err(crate::terr!("unknown num: {name}", "num inconnu: {name}")),
    }
}
