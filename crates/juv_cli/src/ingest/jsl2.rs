//! Lexer JS — scan numérique (`num`/`dig`) extrait de `jsl.rs` :
//! décimal/`0x`, séparateurs `_`, exposants.

use super::jsl::T;

/// Chiffre ou `_` suivi d'un chiffre (séparateurs `1_000` JS).
fn dig(b: &[u8], i: usize) -> bool {
    b.get(i).is_some_and(|c| {
        c.is_ascii_digit()
            || (c == &b'_'
                && b.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
    })
}

pub(super) fn num(b: &[u8], i: &mut usize) -> Result<T, String> {
    let st = *i;
    if b[*i] == b'0' && matches!(b.get(*i + 1), Some(b'x') | Some(b'X')) {
        *i += 2;
        let h = *i;
        while *i < b.len()
            && (b[*i].is_ascii_hexdigit() || b[*i] == b'_')
        {
            *i += 1;
        }
        let t = std::str::from_utf8(&b[h..*i]).map_err(|_| "hex")?;
        let v = u128::from_str_radix(&t.replace('_', ""), 16)
            .map_err(|_| juv_rt::terr!("hex invalid", "hex invalide"))?;
        return Ok(T::Num(v as f64));
    }
    while dig(b, *i) {
        *i += 1;
    }
    if b.get(*i) == Some(&b'.') && dig(b, *i + 1) {
        *i += 1;
        while dig(b, *i) {
            *i += 1;
        }
    }
    if matches!(b.get(*i), Some(b'e') | Some(b'E')) {
        *i += 1;
        if matches!(b.get(*i), Some(b'+') | Some(b'-')) {
            *i += 1;
        }
        while dig(b, *i) {
            *i += 1;
        }
    }
    let t = std::str::from_utf8(&b[st..*i]).map_err(|_| "num")?;
    let t = t.replace('_', "");
    Ok(T::Num(t.parse().map_err(|_| juv_rt::terr!("unreadable number '{t}'", "nombre '{t}'"))?))
}
