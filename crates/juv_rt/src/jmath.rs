//! `jmath(op, a, b?)` — one builtin for the `Math.*` JS
//! without Juv equivalent: log/log2/log10, exp, sin/cos/tan,
//! asin/acos/atan/atan2, cbrt, hypot, random.
//! (JS `number` = f64 — results always Float.)

use crate::RtValue;

/// `jmath` dispatch — the 1st arg is the operation name.
pub fn jmath(args: &[RtValue]) -> Result<RtValue, String> {
    let [RtValue::Str(op), rest @ ..] = args else {
        return Err(crate::terr!("jmath expects (op, args…)", "jmath attend (op, args…)"));
    };
    if op == "random" {
        return Ok(RtValue::Float(jrand()));
    }
    let f = |i: usize| -> Result<f64, String> {
        match rest.get(i) {
            Some(RtValue::Int(n)) => Ok(*n as f64),
            Some(RtValue::Float(x)) => Ok(*x),
            Some(v) => {
                Err(crate::terr!("jmath: number expected, got {}", "jmath : nombre attendu, reçu {}", v.type_name()))
            }
            None => Err(crate::terr!("jmath: missing arg", "jmath : arg manquant")),
        }
    };
    // `sqrt`/`floor`/`abs`/… — mêmes ops que l'ingest `Math.*` (B21),
    // pour un appel `jmath(op, …)` direct en juv.
    let x = f(0)?;
    if let Some(v) = match op.as_str() {
        "sqrt" => Some(x.sqrt()),
        "floor" => Some(x.floor()),
        "ceil" => Some(x.ceil()),
        "round" => Some(x.round()),
        "trunc" => Some(x.trunc()),
        "abs" => Some(x.abs()),
        "sign" => Some(if x >= 0.0 { 1.0 } else { -1.0 }),
        "pow" => Some(x.powf(f(1)?)),
        "max" | "min" => {
            let mut m = x;
            for i in 1..rest.len() {
                let v = f(i)?;
                m = if op == "max" { m.max(v) } else { m.min(v) };
            }
            Some(m)
        }
        _ => None,
    } {
        return Ok(RtValue::Float(v));
    }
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

/// `Math.random()` ∈ [0,1) — xorshift64 seeded on the clock
/// (nanos — each call re-seeds, zero dependency).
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
