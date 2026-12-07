//! `jmath(op, a, b?)` — un seul builtin pour les `Math.*` JS
//! sans équivalent Juv : log/log2/log10, exp, sin/cos/tan,
//! asin/acos/atan/atan2, cbrt, hypot, random.
//! (JS `number` = f64 — résultats toujours Float.)

use crate::RtValue;

/// Dispatch `jmath` — le 1er arg est le nom d'opération.
pub fn jmath(args: &[RtValue]) -> Result<RtValue, String> {
    let [RtValue::Str(op), rest @ ..] = args else {
        return Err("jmath attend (op, args…)".into());
    };
    if op == "random" {
        return Ok(RtValue::Float(jrand()));
    }
    let f = |i: usize| -> Result<f64, String> {
        match rest.get(i) {
            Some(RtValue::Int(n)) => Ok(*n as f64),
            Some(RtValue::Float(x)) => Ok(*x),
            Some(v) => {
                Err(format!("jmath : nombre attendu, reçu {}", v.type_name()))
            }
            None => Err("jmath : arg manquant".into()),
        }
    };
    let x = f(0)?;
    Ok(RtValue::Float(match op.as_str() {
        "log" => x.ln(),
        "log2" => x.log2(),
        "log10" => x.log10(),
        "exp" => x.exp(),
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "asin" => x.asin(),
        "acos" => x.acos(),
        "atan" => x.atan(),
        "atan2" => x.atan2(f(1)?),
        "cbrt" => x.cbrt(),
        "hypot" => {
            let mut s = x * x;
            for i in 1..rest.len() {
                let v = f(i)?;
                s += v * v;
            }
            s.sqrt()
        }
        "expm1" => x.exp_m1(),
        "log1p" => x.ln_1p(),
        _ => return Err(format!("Math.{op} v0")),
    }))
}

/// `Math.random()` ∈ [0,1) — xorshift64 grainé sur l'horloge
/// (nanos — chaque appel re-graine, zéro dépendance).
fn jrand() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let mut s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e3779b97f4a7c15);
    s ^= s << 13;
    s ^= s >> 7;
    s ^= s << 17;
    (s >> 11) as f64 / (1u64 << 53) as f64
}
