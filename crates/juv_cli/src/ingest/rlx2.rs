//! Lexer Rust — helpers : `num` (déc/`0x`/`0o`/`0b`, `_`, expo,
//! suffixe type sauté ; `.` refusé si `..` suit — `0..5`), `raw`
//! (`r"…"`/`r#"…"#`/`b"…"`/`br"…"`), `chr` (`'x'`/échappements →
//! Str), `byte` (`b'x'` → Num).

use super::jsl::T;

/// Nombre : `0x`/`0o`/`0b`/décimal, `_` ignorés, suffixe sauté.
/// A `.` is only taken if followed by a digit and not
/// preceded by another `.` (protects `1..2`).
pub fn num(s: &str, i: &mut usize) -> Result<T, String> {
    let b = s.as_bytes();
    let j = *i;
    if b[*i] == b'0'
        && matches!(b.get(*i + 1), Some(b'x') | Some(b'o') | Some(b'b'))
    {
        let r = b[*i + 1];
        *i += 2;
        let j2 = *i;
        let ok = |c: u8| match r {
            b'x' => c.is_ascii_hexdigit(),
            b'o' => matches!(c, b'0'..=b'7'),
            _ => matches!(c, b'0' | b'1'),
        };
        while *i < b.len() && (ok(b[*i]) || b[*i] == b'_') {
            *i += 1;
        }
        let w = s[j2..*i].replace('_', "");
        while *i < b.len()
            && (b[*i].is_ascii_alphanumeric() || b[*i] == b'_')
        {
            *i += 1; // suffixe sauté
        }
        let (d, base) = match r {
            b'x' => (16, "hex"),
            b'o' => (8, "octal"),
            _ => (2, "binaire"),
        };
        let x = u64::from_str_radix(&w, d)
            .map_err(|_| juv_rt::terr!("unreadable {base} number `{w}`", "nombre {base} `{w}` illisible"))?;
        return Ok(T::Num(x as f64));
    }
    let mut dot = false;
    while *i < b.len() {
        let c = b[*i];
        if c.is_ascii_digit() || c == b'_' {
            *i += 1;
        } else if c == b'.'
            && !dot
            && b.get(*i + 1).is_some_and(|d| d.is_ascii_digit())
            && b.get(*i - 1) != Some(&b'.')
        {
            dot = true;
            *i += 1;
        } else if (c == b'e' || c == b'E')
            && b.get(*i + 1).is_some_and(|d| {
                d.is_ascii_digit() || *d == b'+' || *d == b'-'
            })
        {
            *i += 2;
        } else {
            break;
        }
    }
    let end = *i; // fin du noyau numérique
    while *i < b.len()
        && (b[*i].is_ascii_alphanumeric() || b[*i] == b'_')
    {
        *i += 1; // suffixe `i32`/`usize`/`f64`… sauté
    }
    let w = &s[j..*i];
    s[j..end]
        .replace('_', "")
        .parse::<f64>()
        .map(T::Num)
        .map_err(|_| juv_rt::terr!("unreadable Rust number `{w}`", "nombre Rust `{w}` illisible"))
}

/// `r"…"` `r#"…"#` `b"…"` `br"…"` — no escapes; `#`
/// répétés en ouverture = fermeture exigée.
pub fn raw(s: &str, i: &mut usize) -> Result<String, String> {
    let b = s.as_bytes();
    *i += if b[*i] == b'b' { 1 } else { 0 }; // `b`
    if b.get(*i) == Some(&b'r') {
        *i += 1;
    }
    let j = *i;
    while b.get(*i) == Some(&b'#') {
        *i += 1;
    }
    let n = *i - j; // nb de `#`
    if b.get(*i) != Some(&b'"') {
        return Err(juv_rt::terr!("malformed Rust raw string", "chaîne brute Rust mal formée"));
    }
    *i += 1;
    let start = *i;
    while *i < b.len() {
        if b[*i] == b'"'
            && (0..n).all(|k| b.get(*i + 1 + k) == Some(&b'#'))
        {
            let out = s[start..*i].to_string();
            *i += 1 + n;
            return Ok(out);
        }
        *i += 1;
    }
    Err(juv_rt::terr!("unclosed Rust raw string", "chaîne brute Rust non fermée"))
}

/// `'x'`/`'\n'`/`'\x41'` → Str (Juv has no char type).
pub fn chr(s: &str, i: &mut usize) -> Result<String, String> {
    super::clx2::string(s, i, b'\'')
}

/// `b'x'` → Num (code octet).
pub fn byte(s: &str, i: &mut usize) -> Result<f64, String> {
    *i += 1; // `b`
    let c = chr(s, i)?;
    Ok(c.chars().next().unwrap_or('\0') as u32 as f64)
}
