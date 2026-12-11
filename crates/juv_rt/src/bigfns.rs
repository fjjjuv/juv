//! Floats décimaux arbitraires (M8 suite) — `bigf` canonise,
//! `bigf_add`/`bigf_sub`/`bigf_mul`/`bigf_div`/`bigf_cmp` on
//! `-?d+(.d+)?` strings. Integer mantissas via `bigops` —
//! arithmétique exacte, aucune perte binaire. `bigf_div` :
//! default precision 20 decimals (optional 3rd arg, ≤200).

use crate::bigops as ops;
use crate::rt_value::RtValue;

const PREC: usize = 20;
const MAXPREC: usize = 200;

pub fn call_bigf(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    if name == "bigf" {
        let Some(x) = args.first().and_then(str_of) else {
            return Err(crate::terr!("bigf(n|str) expected", "bigf(n|str) attendu"));
        };
        return Ok(RtValue::Str(canon(&x)?));
    }
    let (Some(a), Some(b)) =
        (args.first().and_then(str_of), args.get(1).and_then(str_of))
    else {
        return Err(crate::terr!("{name}(n|str, n|str) expected", "{name}(n|str, n|str) attendu"));
    };
    let (ma, sa) = parse(&canon(&a)?)?;
    let (mb, sb) = parse(&canon(&b)?)?;
    match name {
        "bigf_add" => {
            let s = sa.max(sb);
            Ok(RtValue::Str(fmt(
                &ops::add(&up(&ma, s - sa), &up(&mb, s - sb)),
                s,
            )))
        }
        "bigf_sub" => {
            let s = sa.max(sb);
            Ok(RtValue::Str(fmt(
                &ops::sub(&up(&ma, s - sa), &up(&mb, s - sb)),
                s,
            )))
        }
        "bigf_mul" => Ok(RtValue::Str(fmt(&ops::mul(&ma, &mb), sa + sb))),
        "bigf_div" => {
            let p = match args.get(2) {
                Some(RtValue::Int(i)) => (*i).clamp(1, MAXPREC as i64) as usize,
                None => PREC,
                _ => return Err(crate::terr!("bigf_div(a, b, prec?): int prec expected", "bigf_div(a, b, prec?) : prec entier attendu")),
            };
            if ops::cmp(&mb, "0") == 0 {
                return Err(crate::terr!("division by zero (bigf)", "division par zéro (bigf)"));
            }
            let q = crate::bigdiv::div(&up(&ma, sb + p), &up(&mb, sa))?;
            Ok(RtValue::Str(fmt(&q, p)))
        }
        "bigf_cmp" => {
            let s = sa.max(sb);
            Ok(RtValue::Int(ops::cmp(&up(&ma, s - sa), &up(&mb, s - sb))))
        }
        _ => Err(crate::terr!("unknown builtin '{name}'", "builtin inconnu '{name}'")),
    }
}

fn str_of(v: &RtValue) -> Option<String> {
    match v {
        RtValue::Str(s) => Some(s.clone()),
        RtValue::Int(i) => Some(i.to_string()),
        RtValue::Float(f) => Some(format!("{f}")),
        _ => None,
    }
}

/// Canonicalizes `-?d+(.d+)?`: leading/trailing zeros, `-0` → `0`.
fn canon(s: &str) -> Result<String, String> {
    let s = s.trim();
    let (neg, t) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (ip, fp) = match t.find('.') {
        Some(d) => (&t[..d], &t[d + 1..]),
        None => (t, ""),
    };
    if ip.is_empty()
        || !ip.bytes().all(|b| b.is_ascii_digit())
        || !fp.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(crate::terr!("invalid big float '{s}'", "float big invalide '{s}'"));
    }
    let ip = ip.trim_start_matches('0');
    let ip = if ip.is_empty() { "0" } else { ip };
    let fp = fp.trim_end_matches('0');
    let out = if fp.is_empty() {
        ip.to_string()
    } else {
        format!("{ip}.{fp}")
    };
    Ok(if neg && out != "0" { format!("-{out}") } else { out })
}

/// `"123.45"` → (mantisse `"-12345"`, scale `2`) ; `"-12"` → (`"-12"`, 0).
fn parse(s: &str) -> Result<(String, usize), String> {
    let Some(d) = s.find('.') else {
        return Ok((s.to_string(), 0));
    };
    Ok((format!("{}{}", &s[..d], &s[d + 1..]), s.len() - d - 1))
}

/// Mantissa × 10^k (shifts right, sign preserved).
fn up(m: &str, k: usize) -> String {
    if k == 0 {
        return m.to_string();
    }
    let z = "0".repeat(k);
    match m.strip_prefix('-') {
        Some(d) => format!("-{d}{z}"),
        None => format!("{m}{z}"),
    }
}

/// Mantisse + scale → string canonique (`fmt("12345", 2)` → `123.45`).
fn fmt(m: &str, scale: usize) -> String {
    if scale == 0 {
        return m.to_string();
    }
    let (neg, d) = match m.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, m),
    };
    let j = if d.len() <= scale {
        format!("0.{:0>scale$}", d, scale = scale)
    } else {
        format!("{}.{}", &d[..d.len() - scale], &d[d.len() - scale..])
    };
    let j = canon(&j).unwrap_or(j);
    if neg && j != "0" { format!("-{j}") } else { j }
}
