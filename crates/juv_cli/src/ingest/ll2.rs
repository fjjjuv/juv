//! Lua lexer helpers: long strings `[[…]]`/`[=[…]=]`,
//! courtes `'…'`/`"…"`, nombres déc/hex/exp.

use super::jsl::T;

/// opening `[=*[` → (level `=`, index after the `[`).
pub(super) fn long_open(b: &[u8], i: usize) -> Option<(usize, usize)> {
    if b.get(i) != Some(&b'[') {
        return None;
    }
    let mut j = i + 1;
    while b.get(j) == Some(&b'=') {
        j += 1;
    }
    (b.get(j) == Some(&b'[')).then(|| (j - i - 1, j + 1))
}

/// `[[…]]`/`[=[…]=]` → contenu (newline initiale ignorée).
pub(super) fn long_str(b: &[u8], i: usize) -> Result<(String, usize), String> {
    let (lvl, mut i) = long_open(b, i).unwrap();
    i += (b.get(i) == Some(&b'\n')) as usize;
    let st = i;
    while i < b.len() {
        if b[i] == b']' {
            let mut j = i + 1;
            while b.get(j) == Some(&b'=') {
                j += 1;
            }
            if j - i - 1 == lvl && b.get(j) == Some(&b']') {
                let s = String::from_utf8_lossy(&b[st..i]);
                return Ok((s.into_owned(), j + 1));
            }
        }
        i += 1;
    }
    Err(juv_rt::terr!("unclosed long string", "chaîne longue non fermée"))
}

/// `'…'`/`"…"` → contenu décodé (échappements usuels).
pub(super) fn short_str(b: &[u8], q: u8, i: usize) -> Result<(String, usize), String> {
    let (mut s, mut j) = (String::new(), i + 1);
    while j < b.len() && b[j] != q {
        if b[j] == b'\\' {
            j += 1;
            let c = *b.get(j).ok_or(juv_rt::terr!("truncated escape", "échappement tronqué"))?;
            s.push(match c {
                b'n' => '\n', b't' => '\t', b'r' => '\r',
                other => other as char,
            });
        } else {
            s.push(b[j] as char);
        }
        j += 1;
    }
    if j >= b.len() {
        return Err(juv_rt::terr!("unclosed string", "chaîne non fermée"));
    }
    Ok((s, j + 1))
}

/// Nombre déc/hex/exp — `.` suivi d'un autre `.` = concat `..`.
pub(super) fn num(b: &[u8], mut i: usize) -> Result<(T, usize), String> {
    let st = i;
    if b[i] == b'0' && matches!(b.get(i + 1), Some(b'x') | Some(b'X')) {
        let h = i + 2;
        i += 2;
        while i < b.len() && b[i].is_ascii_hexdigit() {
            i += 1;
        }
        let n = u64::from_str_radix(
            std::str::from_utf8(&b[h..i]).unwrap(), 16)
            .map_err(|_| juv_rt::terr!("hex invalid", "hexa invalide"))?;
        return Ok((T::Num(n as f64), i));
    }
    while i < b.len()
        && (b[i].is_ascii_digit()
            || (b[i] == b'.' && b.get(i + 1) != Some(&b'.')))
    {
        i += 1;
    }
    if matches!(b.get(i), Some(b'e') | Some(b'E')) {
        i += 1 + matches!(b.get(i + 1), Some(b'+') | Some(b'-')) as usize;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    let n: f64 = std::str::from_utf8(&b[st..i])
        .unwrap().parse().map_err(|_| juv_rt::terr!("number invalid", "nombre invalide"))?;
    Ok((T::Num(n), i))
}

