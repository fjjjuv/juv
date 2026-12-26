//! JS lexer strings and templates (`jsl.rs`) — escapes
//! `\n \t \r \\ \' \" \0 \xNN \uNNNN`, templates `` `…${…}… `` whose
//! `${…}` content is re-lexed recursively (balanced
//! braces, inner strings respected).

use super::jsl::{lex, Pt, T};

/// `\x` escape → bytes into `out`.
fn esc(b: &[u8], i: &mut usize, out: &mut Vec<u8>) -> Result<(), String> {
    *i += 1;
    let Some(&c) = b.get(*i) else { return Err(juv_rt::terr!("truncated escape", "échappement tronqué")) };
    *i += 1;
    let s = match c {
        b'n' => "\n", b't' => "\t", b'r' => "\r", b'\\' => "\\",
        b'\'' => "'", b'"' => "\"", b'0' => "\0", b'b' => "\x08",
        b'f' => "\x0c", b'v' => "\x0b", b'`' => "`", b'$' => "$",
        b'x' | b'u' => {
            let w = if c == b'x' { 2 } else { 4 };
            if *i + w > b.len() {
                return Err(juv_rt::terr!("short hex escape", "échappement hex court"));
            }
            let h = std::str::from_utf8(&b[*i..*i + w]).map_err(|_| "hex")?;
            let v = u32::from_str_radix(h, 16).map_err(|_| juv_rt::terr!("hex invalid", "hex invalide"))?;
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

/// `'…'`/`"…"` — advances `i` past the closing quote.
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
            b'\n' => return Err(juv_rt::terr!("string unclosed", "chaîne non fermée")),
            _ => {
                out.push(c);
                *i += 1;
            }
        }
    }
    Err(juv_rt::terr!("string unclosed", "chaîne non fermée"))
}

/// End of a raw string inside a `${…}`: advances past the quote.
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
        let Some(&c) = b.get(*i) else { return Err(juv_rt::terr!("unclosed template", "gabarit non fermé")) };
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
                    // Each arm owns its advance: `skip_str`
                    // leaves *i after the quote (the next `}` must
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
