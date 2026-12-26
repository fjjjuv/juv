//! Python string escapes for `pytokf.rs`: `\n \xNN \uXXXX
//! \UXXXXXXXX \777` + raw (backslash littéral) + UTF-8 multioctet.

/// One string char (escape or raw) → pushed into `out`.
/// Returns consumed bytes. `raw`: everything is literal.
pub fn esc(s: &[u8], raw: bool, out: &mut String) -> Result<usize, String> {
    if s[0] != b'\\' || raw {
        return push_char(s, out);
    }
    let c = s.get(1).copied().unwrap_or(b'\\');
    let simple = match c {
        b'n' => Some('\n'),
        b't' => Some('\t'),
        b'r' => Some('\r'),
        b'b' => Some('\u{8}'),
        b'f' => Some('\u{c}'),
        b'v' => Some('\u{b}'),
        b'a' => Some('\u{7}'),
        _ => None,
    };
    if let Some(ch) = simple {
        out.push(ch);
        return Ok(2);
    }
    Ok(match c {
        b'x' => hex(s, 2, out)?,
        b'u' => hex(s, 4, out)?,
        b'U' => hex(s, 8, out)?,
        b'0'..=b'7' => {
            let n = s[1..]
                .iter()
                .take(3)
                .take_while(|c| matches!(c, b'0'..=b'7'))
                .count();
            let v = u32::from_str_radix(
                std::str::from_utf8(&s[1..1 + n]).map_err(|_| "utf8")?,
                8,
            )
            .unwrap_or(u32::from(b'?'));
            out.push(char::from_u32(v).unwrap_or('?'));
            n + 1
        }
        b'\n' => 2,
        _ => {
            out.push('\\');
            push_char(&s[1..], out)? + 1
        }
    })
}

/// `\xNN`/`\uXXXX`/`\UXXXXXXXX`: `n` hex digits after `\?`.
fn hex(s: &[u8], n: usize, out: &mut String) -> Result<usize, String> {
    let e = 2 + n;
    let h = std::str::from_utf8(s.get(2..e).ok_or_else(|| juv_rt::terr!("truncated \\x", "\\x tronqué"))?)
        .map_err(|_| "utf8".to_string())?;
    let v = u32::from_str_radix(h, 16).map_err(|_| juv_rt::terr!("invalid \\x", "\\x invalide"))?;
    out.push(char::from_u32(v).unwrap_or('\u{fffd}'));
    Ok(e)
}

/// Pushes the next raw UTF-8 char into `out`.
fn push_char(s: &[u8], out: &mut String) -> Result<usize, String> {
    let n = utf8_len(s[0]);
    out.push_str(
        std::str::from_utf8(s.get(..n).ok_or(juv_rt::terr!("truncated utf8", "utf8 tronqué"))?)
            .map_err(|_| "utf8")?,
    );
    Ok(n)
}

fn utf8_len(b: u8) -> usize {
    match b {
        0..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        _ => 4,
    }
}
