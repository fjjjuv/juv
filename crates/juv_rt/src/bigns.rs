//! Bignum + tenseurs (M8 v0) — `big_add`/`big_sub`/`big_mul`/
//! `big_div`/`big_rem`/`big_cmp`
//! on **arbitrary** decimal integers (strings or Juv ints → Str of
//! chiffres, cap 4096 digits) ; `reshape(list, dims)` → listes
//! nested (n-dim views, tensor/polyhedron IR foundation).
//! Arithmetic in `bigops.rs`.

use crate::rt_value::RtValue;
use std::sync::{Arc, Mutex};

pub const BIG_FNS: &[&str] = &[
    "big_add", "big_sub", "big_mul", "big_div", "big_rem", "big_cmp",
    "big", "reshape", "bigf", "bigf_add", "bigf_sub", "bigf_mul",
    "bigf_div", "bigf_cmp",
];

use crate::bigops as ops;

/// `big_add("9999999999999999999", "1")` → `"10000000000000000000"`.
pub fn call_big(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    if name.starts_with("bigf") {
        return crate::bigfns::call_bigf(name, args);
    }
    match name {
        "big" => {
            let Some(d) = args.first().and_then(digits_of) else {
                return Err(crate::terr!("big(n|str) expected", "big(n|str) attendu"));
            };
            Ok(RtValue::Str(d))
        }
        "reshape" => reshape(args),
        _ => {
            let (Some(a), Some(b)) =
                (args.first().and_then(digits_of), args.get(1).and_then(digits_of))
            else {
                return Err(crate::terr!("{name}(n|str, n|str) expected", "{name}(n|str, n|str) attendu"));
            };
            match name {
                "big_add" => Ok(RtValue::Str(ops::add(&a, &b))),
                "big_sub" => Ok(RtValue::Str(ops::sub(&a, &b))),
                "big_mul" => Ok(RtValue::Str(ops::mul(&a, &b))),
                "big_div" => Ok(RtValue::Str(crate::bigdiv::div(&a, &b)?)),
                "big_rem" => Ok(RtValue::Str(crate::bigdiv::rem(&a, &b)?)),
                "big_cmp" => Ok(RtValue::Int(ops::cmp(&a, &b))),
                _ => Err(crate::terr!("unknown builtin '{name}'", "builtin inconnu '{name}'")),
            }
        }
    }
}

/// Int/Str → canonical decimal digits (`-` kept at the front).
fn digits_of(v: &RtValue) -> Option<String> {
    let s = match v {
        RtValue::Int(i) => i.to_string(),
        RtValue::Str(s) => s.clone(),
        _ => return None,
    };
    canon(&s).then(|| canon_str(&s))
}

fn canon(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    !s.is_empty()
        && s.len() <= 4096
        && s.bytes().all(|b| b.is_ascii_digit())
}

/// `-00012` → `-12` ; `000` → `0` ; `-0` → `0`.
pub(crate) fn canon_str(s: &str) -> String {
    let (neg, d) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let d = d.trim_start_matches('0');
    let d = if d.is_empty() { "0" } else { d };
    if neg && d != "0" {
        format!("-{d}")
    } else {
        d.to_string()
    }
}

/// `reshape([1..6], [2,3])` → `[[1,2,3],[4,5,6]]` — produit(dims) =
/// required len; `dims` = list of ints > 0.
fn reshape(args: &[RtValue]) -> Result<RtValue, String> {
    let (Some(RtValue::List(l)), Some(RtValue::List(d))) =
        (args.first(), args.get(1))
    else {
        return Err(crate::terr!("reshape(list, dims) expected", "reshape(list, dims) attendu"));
    };
    let flat = l.lock().unwrap().clone();
    let dims: Vec<usize> = d
        .lock()
        .unwrap()
        .iter()
        .filter_map(|v| match v {
            RtValue::Int(i) if *i > 0 => Some(*i as usize),
            _ => None,
        })
        .collect();
    if dims.is_empty() || dims.iter().product::<usize>() != flat.len() {
        return Err(crate::terr!(
            "reshape: product(dims)={} != len {}", "reshape : produit(dims)={} ≠ len {}",
            dims.iter().product::<usize>(),
            flat.len()
        ));
    }
    fn build(vs: &[RtValue], dims: &[usize]) -> RtValue {
        if dims.len() == 1 {
            return RtValue::List(Arc::new(Mutex::new(vs.to_vec())));
        }
        let n: usize = dims[1..].iter().product();
        RtValue::List(Arc::new(Mutex::new(
            vs.chunks(n).map(|c| build(c, &dims[1..])).collect(),
        )))
    }
    Ok(build(&flat, &dims))
}
