//! Chaînes et gabarits du lexer JS (`jsl.rs`) — échappements
//! `\n \t \r \\ \' \" \0 \xNN \uNNNN`, gabarits `` `…${…}… `` dont
//! le contenu `${…}` est relexé récursivement (accolades
//! équilibrées, chaînes internes respectées).

use super::jsl::{lex, Pt, T};

/// Échappement `\x` → octets dans `out`.
fn esc(b: &[u8], i: &mut usize, out: &mut Vec<u8>) -> Result<(), String> {
    *i += 1;
    let Some(&c) = b.get(*i) else { return Err("échappement tronqué".into()) };
    *i += 1;
    let s = match c {
        b'n' => "\n", b't' => "\t", b'r' => "\r", b'\\' => "\\",
        b'\'' => "'", b'"' => "\"", b'0' => "\0", b'b' => "\x08",
        b'f' => "\x0c", b'v' => "\x0b", b'`' => "`", b'$' => "$",
        b'x' | b'u' => {
            let w = if c == b'x' { 2 } else { 4 };
            if *i + w > b.len() {
                return Err("échappement hex court".into());
            }
            let h = std::str::from_utf8(&b[*i..*i + w]).map_err(|_| "hex")?;
            let v = u32::from_str_radix(h, 16).map_err(|_| "hex invalide")?;
            *i += w;
            let ch = char::from_u32(v).unwrap_or('�');
            out.extend_from_slice(ch.to_string().as_bytes());
            return Ok(());
        }
        c => {
            out.push(c);
            return Ok(());
        }
    };
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

/// `'…'`/`"…"` — avance `i` au-delà du quote fermant.
pub fn quoted(b: &[u8], i: &mut usize, q: u8) -> Result<String, String> {
    *i += 1;
    let mut out = Vec::new();
    while let Some(&c) = b.get(*i) {
        match c {
            c if c == q => {
                *i += 1;
                return String::from_utf8(out).map_err(|_| "utf8".into());
            }
            b'\\' => esc(b, i, &mut out)?,
            b'\n' => return Err("chaîne non fermée".into()),
            _ => {
                out.push(c);
                *i += 1;
            }
        }
    }
    Err("chaîne non fermée".into())
}

/// Fin d'une chaîne brute dans un `${…}` : avance après le quote.
fn skip_str(b: &[u8], i: &mut usize) {
    let q = b[*i];
    *i += 1;
    while *i < b.len() && b[*i] != q {
        *i += if b[*i] == b'\\' { 2 } else { 1 };
    }
    *i = (*i + 1).min(b.len());
}

/// `…${ex}…` → `T::Tpl` ; `${…}` relexé via `lex` (récursif).
pub fn tpl(b: &[u8], i: &mut usize) -> Result<T, String> {
    *i += 1;
    let (mut parts, mut cur) = (vec![], Vec::new());
    loop {
        let Some(&c) = b.get(*i) else { return Err("gabarit non fermé".into()) };
        match c {
            b'`' => {
                *i += 1;
                break;
            }
            b'\\' => esc(b, i, &mut cur)?,
            b'$' if b.get(*i + 1) == Some(&b'{') => {
                parts.push(Pt::Tx(std::mem::take(&mut cur)));
                *i += 2;
                let st = *i;
                let mut d = 1;
                while *i < b.len() && d > 0 {
                    // Chaque bras possède son avancement : `skip_str`
                    // laisse *i après le quote (le `}` suivant doit
                    // rester visible — bug `${"x"}`/`${`t`}`).
                    match b[*i] {
                        b'{' => {
                            d += 1;
                            *i += 1;
                        }
                        b'}' => {
                            d -= 1;
                            if d > 0 {
                                *i += 1;
                            }
                        }
                        b'\'' | b'"' | b'`' => skip_str(b, i),
                        _ => *i += 1,
                    }
                }
                let inner = std::str::from_utf8(&b[st..(*i).min(b.len())])
                    .map_err(|_| "utf8")?;
                *i = (*i + 1).min(b.len());
                parts.push(Pt::Ex(lex(inner)?));
            }
            _ => {
                cur.push(c);
                *i += 1;
            }
        }
    }
    if !cur.is_empty() {
        parts.push(Pt::Tx(cur));
    }
    Ok(T::Tpl(parts))
}
