//! Long decimal division (M8) — `a / b` truncated toward 0 and
//! remainder signed like the dividend (C/Rust semantics):
//! grade-school, digit by digit, ≤9 subtractions per column. `div`/`rem` signed.

use crate::bigops::{cmp_abs, digits, sub_abs};
use std::cmp::Ordering;

/// `a // b` truncated toward zero. `b == 0` → error.
pub fn div(a: &str, b: &str) -> Result<String, String> {
    let (na, nb) = (a.starts_with('-'), b.starts_with('-'));
    let (da, db) = (digits(a), digits(b));
    if db == "0" {
        return Err(crate::terr!("big_div: division by zero", "big_div : division par zéro"));
    }
    let (q, _) = divmod_abs(da, db);
    Ok(apply_sign(na != nb, q))
}

/// `a % b` — remainder takes the dividend's sign (like C/Rust `%`).
pub fn rem(a: &str, b: &str) -> Result<String, String> {
    let (da, db) = (digits(a), digits(b));
    if db == "0" {
        return Err(crate::terr!("big_rem: division by zero", "big_rem : division par zéro"));
    }
    let (_, r) = divmod_abs(da, db);
    Ok(apply_sign(a.starts_with('-'), r))
}

fn apply_sign(neg: bool, s: String) -> String {
    if s == "0" {
        "0".into()
    } else if neg {
        format!("-{s}")
    } else {
        s
    }
}

/// positive `(q, r)` — accumulated quotient, rolling remainder r*10+digit.
fn divmod_abs(a: &str, b: &str) -> (String, String) {
    if cmp_abs(a, b) == Ordering::Less {
        return ("0".into(), a.to_string());
    }
    let (mut q, mut r) = (String::new(), "0".to_string());
    for c in a.bytes() {
        r = trim(&format!("{r}{}", c as char));
        let mut d = 0u8;
        while cmp_abs(&r, b) != Ordering::Less {
            r = trim(&sub_abs(&r, b));
            d += 1;
        }
        q.push((b'0' + d) as char);
    }
    (trim(&q), trim(&r))
}

fn trim(s: &str) -> String {
    let t = s.trim_start_matches('0');
    if t.is_empty() { "0".into() } else { t.into() }
}
