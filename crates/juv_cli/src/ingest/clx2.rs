//! Lexer C — helpers : `num` (décimal/`0x`/expo, suffixe
//! `uUlLfF` ignoré) et `string` (`"…"`/`'…'`, échappements usuels).

use super::jsl::T;

/// Nombre : décimal/`0x`/expo ; suffixe `uUlLfF` sauté.
pub fn num(s: &str, i: &mut usize) -> Result<T, String> {
    let b = s.as_bytes();
    let j = *i;
    if b[*i] == b'0' && matches!(b.get(*i + 1), Some(b'x') | Some(b'X')) {
        *i += 2;
        let j2 = *i;
        while *i < b.len() && (b[*i].is_ascii_hexdigit() || b[*i] == b'_') {
            *i += 1;
        }
        while *i < b.len() && b"uUlLfF".contains(&b[*i]) {
            *i += 1;
        }
        let t = s[j2..*i].trim_end_matches(['u', 'U', 'l', 'L', 'f', 'F']);
        let x = u64::from_str_radix(&t.replace('_', ""), 16)
            .map_err(|_| juv_rt::terr!("hex C `{t}` unreadable", "hex C `{t}` illisible"))?;
        return Ok(T::Num(x as f64));
    }
    while *i < b.len()
        && (b[*i].is_ascii_alphanumeric() || b"._".contains(&b[*i]))
    {
        *i += 1;
    }
    let w = &s[j..*i];
    let core = w.trim_end_matches(['u', 'U', 'l', 'L', 'f', 'F']);
    core.replace('_', "")
        .parse::<f64>()
        .map(T::Num)
        .map_err(|_| juv_rt::terr!("number C `{w}` unreadable", "nombre C `{w}` illisible"))
}

/// `"…"`/`'…'` — échappements `\n \t \\ \" \' \0 \xNN` usuels.
pub fn string(s: &str, i: &mut usize, q: u8) -> Result<String, String> {
    let b = s.as_bytes();
    *i += 1;
    let mut out = String::new();
    while *i < b.len() && b[*i] != q {
        let c = b[*i];
        if c == b'\\' {
            *i += 1;
            let e = b.get(*i).copied().unwrap_or(b'\\');
            out.push(match e {
                b'n' => '\n',
                b't' => '\t',
                b'r' => '\r',
                b'0' => '\0',
                b'\\' => '\\',
                b'\'' => '\'',
                b'"' => '"',
                _ => e as char,
            });
            *i += 1;
        } else {
            out.push(c as char);
            *i += 1;
        }
    }
    if *i >= b.len() {
        return Err(juv_rt::terr!("unterminated C string", "chaîne C non terminée"));
    }
    *i += 1;
    Ok(out)
}

