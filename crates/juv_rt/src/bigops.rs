//! Arithmétique décimale exacte (M8) — add/sub/mul/cmp sur strings
//! canoniques `-?[0-9]+`. École primaire : O(n) add/sub, O(n²) mul.

use std::cmp::Ordering;

/// Comparaison signée : `-2 < 0 < 3` → -1/0/+1.
pub fn cmp(a: &str, b: &str) -> i64 {
    let (na, nb) = (a.starts_with('-'), b.starts_with('-'));
    if na != nb {
        return if na { -1 } else { 1 };
    }
    let o = cmp_abs(digits(a), digits(b));
    let o = if na { o.reverse() } else { o };
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// Addition signée — réduction aux 4 cas (signe, ordre des absolus).
pub fn add(a: &str, b: &str) -> String {
    let (na, nb) = (a.starts_with('-'), b.starts_with('-'));
    let (da, db) = (digits(a), digits(b));
    if na == nb {
        return sign(na, add_abs(da, db));
    }
    match cmp_abs(da, db) {
        Ordering::Greater => sign(na, sub_abs(da, db)),
        Ordering::Less => sign(nb, sub_abs(db, da)),
        Ordering::Equal => "0".into(),
    }
}

/// Soustraction = addition de l'opposé.
pub fn sub(a: &str, b: &str) -> String {
    let nb = if let Some(r) = b.strip_prefix('-') {
        r.to_string()
    } else {
        format!("-{b}")
    };
    add(a, &nb)
}

/// Multiplication posée — accumulateur de produits par colonne.
pub fn mul(a: &str, b: &str) -> String {
    let (na, nb) = (a.starts_with('-'), b.starts_with('-'));
    let (da, db) = (digits(a), digits(b));
    if da == "0" || db == "0" {
        return "0".into();
    }
    let (x, y) = (da.as_bytes(), db.as_bytes());
    let mut acc = vec![0u32; x.len() + y.len()];
    for (i, &u) in x.iter().rev().enumerate() {
        for (j, &v) in y.iter().rev().enumerate() {
            acc[i + j] += ((u - b'0') as u32) * ((v - b'0') as u32);
        }
    }
    for i in 0..acc.len() - 1 {
        acc[i + 1] += acc[i] / 10;
        acc[i] %= 10;
    }
    let s: String = acc
        .iter()
        .rev()
        .map(|d| (b'0' + *d as u8) as char)
        .collect();
    sign(na != nb, s.trim_start_matches('0'))
}

// ---- internes ----

pub(crate) fn digits(s: &str) -> &str {
    s.strip_prefix('-').unwrap_or(s)
}

fn sign(neg: bool, s: impl AsRef<str>) -> String {
    let s = s.as_ref();
    if s == "0" {
        "0".into()
    } else if neg {
        format!("-{s}")
    } else {
        s.to_string()
    }
}

/// Comparaison de valeurs absolues (len puis lexico).
pub(crate) fn cmp_abs(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then(a.cmp(b))
}

/// `a + b` (positifs) — retenue droite-à-gauche.
fn add_abs(a: &str, b: &str) -> String {
    let (x, y) = (a.as_bytes(), b.as_bytes());
    let mut out = Vec::with_capacity(x.len().max(y.len()) + 1);
    let mut c = 0u8;
    for i in 0..x.len().max(y.len()) {
        let d = c
            + x.iter().rev().nth(i).map(|b| b - b'0').unwrap_or(0)
            + y.iter().rev().nth(i).map(|b| b - b'0').unwrap_or(0);
        out.push(b'0' + d % 10);
        c = d / 10;
    }
    if c > 0 {
        out.push(b'0' + c);
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

/// `a - b` avec a ≥ b (positifs) — emprunt droite-à-gauche.
pub(crate) fn sub_abs(a: &str, b: &str) -> String {
    let (x, y) = (a.as_bytes(), b.as_bytes());
    let mut out = Vec::with_capacity(x.len());
    let mut c = 0i8;
    for i in 0..x.len() {
        let mut d = x[x.len() - 1 - i] as i8 - b'0' as i8 - c
            - y.iter().rev().nth(i).map(|b| (*b - b'0') as i8).unwrap_or(0);
        if d < 0 {
            d += 10;
            c = 1;
        } else {
            c = 0;
        }
        out.push(b'0' + d as u8);
    }
    out.reverse();
    crate::bigns::canon_str(&String::from_utf8(out).unwrap())
}
