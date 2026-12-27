//! Builtins numériques, suite : fonctions flottantes usuelles
//! (sin/cos/exp/log/pow/hypot/atan2/cbrt — mêmes ops que `jmath`).

use crate::RtValue;

pub const NUM2_FNS: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2",
    "exp", "expm1", "log", "log2", "log10", "log1p",
    "hypot", "cbrt", "pow",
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

pub fn call_num2(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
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
