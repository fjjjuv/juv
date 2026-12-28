//! Builtins numériques, suite : fonctions flottantes usuelles
//! (sin/cos/exp/log/pow/hypot/atan2/cbrt — mêmes ops que `jmath`).

use crate::RtValue;

pub const NUM2_FNS: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2",
    "exp", "expm1", "log", "log2", "log10", "log1p",
    "hypot", "cbrt", "pow", "round", "wadd", "wsub", "wmul",
];

fn fof(name: &str, args: &[RtValue], i: usize) -> Result<f64, String> {
    match args.get(i) {
        Some(RtValue::Int(x)) => Ok(*x as f64),
        Some(RtValue::Float(x)) => Ok(*x),
        Some(v) => Err(crate::terr!(
            "{name} expects number, not {}",
            "{name} attend nombre, pas {}",
            v.type_name()
        )),
        None => Err(crate::terr!(
            "{name} expects arg {}",
            "{name} attend l'arg {}",
            i + 1
        )),
    }
}

fn iof(name: &str, args: &[RtValue], i: usize) -> Result<i64, String> {
    match args.get(i) {
        Some(RtValue::Int(x)) => Ok(*x),
        Some(RtValue::Bool(b)) => Ok(*b as i64),
        Some(v) => Err(crate::terr!(
            "{name} expects int, not {}",
            "{name} attend int, pas {}",
            v.type_name()
        )),
        None => Err(crate::terr!(
            "{name} expects arg {}",
            "{name} attend l'arg {}",
            i + 1
        )),
    }
}

pub fn call_num2(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        // `round(x)` → float ; `round(x, n)` → n décimales (Python).
        "round" => {
            let p = match args.len() {
                1 => 1.0,
                2 => 10f64.powi(iof(name, args, 1)? as i32),
                _ => {
                    return Err(crate::terr!(
                        "round expects 1-2 args, got {}",
                        "round attend 1-2 args, reçu {}",
                        args.len()
                    ))
                }
            };
            return Ok(RtValue::Float((fof(name, args, 0)? * p).round() / p));
        }
        // `wadd`/`wsub`/`wmul` — i64 WRAPPING : LCG/PRNG/FNV/
        // checksums où le débordement est la sémantique voulue.
        "wadd" | "wsub" | "wmul" => {
            if args.len() != 2 {
                return Err(crate::terr!(
                    "{name} expects 2 args, got {}",
                    "{name} attend 2 args, reçu {}",
                    args.len()
                ));
            }
            let (x, y) = (iof(name, args, 0)?, iof(name, args, 1)?);
            return Ok(RtValue::Int(match name {
                "wadd" => x.wrapping_add(y),
                "wsub" => x.wrapping_sub(y),
                _ => x.wrapping_mul(y),
            }));
        }
        _ => {}
    }
    let two = matches!(name, "atan2" | "hypot" | "pow");
    let want = if two { 2 } else { 1 };
    if args.len() != want {
        return Err(crate::terr!(
            "{name} expects {want} args, got {}",
            "{name} attend {want} args, reçu {}",
            args.len()
        ));
    }
    let x = fof(name, args, 0)?;
    let v = match name {
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "asin" => x.asin(),
        "acos" => x.acos(),
        "atan" => x.atan(),
        "exp" => x.exp(),
        "expm1" => x.exp_m1(),
        "log" => x.ln(),
        "log2" => x.log2(),
        "log10" => x.log10(),
        "log1p" => x.ln_1p(),
        "cbrt" => x.cbrt(),
        _ => {
            let y = fof(name, args, 1)?;
            match name {
                "atan2" => x.atan2(y),
                "hypot" => x.hypot(y),
                _ => x.powf(y),
            }
        }
    };
    Ok(RtValue::Float(v))
}

/// `divmod(a, b)` — quotient plancher + reste au signe du
/// diviseur (Python : `a == q*b + r`). `Int`/`Bool` admis.
pub(crate) fn divmod(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [_, _] => {}
        _ => {
            return Err(crate::terr!(
                "divmod expects 2 args, got {}", "divmod attend 2 args, reçu {}",
                args.len()
            ))
        }
    }
    let (x, y) = (iof(name, args, 0)?, iof(name, args, 1)?);
    if y == 0 {
        return Err(crate::terr!("divmod by zero", "divmod par zéro"));
    }
    match (x.checked_div(y), x.checked_rem(y)) {
        (Some(q), Some(r)) => {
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
