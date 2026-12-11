//! Helpers du lexer Elixir — `num` (`0x`/`0b`/`0o`/`e±`/`?a`,
//! `.` only followed by a digit for `1..5`) and `atom`
//! (`:name`/`:"q"` → `Id(":name")`).

use super::jsl::T;

pub fn num(s: &str, i: &mut usize) -> Result<T, String> {
    let b = s.as_bytes();
    if b[*i] == b'?' {
        *i += 2;
        return Ok(T::Num(b[*i - 1] as f64));
    }
    let j = *i;
    if b[*i] == b'0'
        && matches!(b.get(*i + 1), Some(b'x') | Some(b'b') | Some(b'o'))
    {
        let base = match b[*i + 1] {
            b'x' => 16,
            b'b' => 2,
            _ => 8,
        };
        *i += 2;
        let j2 = *i;
        while *i < b.len() && (b[*i].is_ascii_alphanumeric() || b[*i] == b'_') {
            *i += 1;
        }
        let t = s[j2..*i].replace('_', "");
        let x = u64::from_str_radix(&t, base)
            .map_err(|_| juv_rt::terr!("number `{t}` unreadable", "nombre `{t}` illisible"))?;
        return Ok(T::Num(x as f64));
    }
    while *i < b.len()
        && (b[*i].is_ascii_digit() || b[*i] == b'_'
            || (b[*i] == b'.'
                && b.get(*i + 1).is_some_and(|c| c.is_ascii_digit())))
    {
        *i += 1;
    }
    if matches!(b.get(*i), Some(b'e') | Some(b'E')) {
        let mut k = *i + 1;
        if matches!(b.get(k), Some(b'+') | Some(b'-')) {
            k += 1;
        }
        if b.get(k).is_some_and(|c| c.is_ascii_digit()) {
            *i = k;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
        }
    }
    s[j..*i]
        .replace('_', "")
        .parse::<f64>()
        .map(T::Num)
        .map_err(|_| juv_rt::terr!("number `{}` unreadable", "nombre `{}` illisible", &s[j..*i]))
}

/// `:name`/`:name?`/`:"q"` → `Id(":name")` (atome).
pub fn atom(s: &str, i: &mut usize) -> Result<T, String> {
    let b = s.as_bytes();
    *i += 1; // `:`
    if matches!(b.get(*i), Some(b'"') | Some(b'\'')) {
        let q = b[*i];
        let inner = super::jls::quoted(b, i, q)?;
        return Ok(T::Id(format!(":{inner}")));
    }
    let j = *i;
    while *i < b.len()
        && (b[*i].is_ascii_alphanumeric()
            || matches!(b[*i], b'_' | b'@' | b'?' | b'!'))
    {
        *i += 1;
    }
    if *i == j {
        return Err(juv_rt::terr!("atom expected, got `{}`", "atome attendu, vu `{}`", b[*i] as char));
    }
    Ok(T::Id(s[j - 1..*i].to_string()))
}
