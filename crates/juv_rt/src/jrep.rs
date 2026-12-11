//! Parser for the regex engine (`jre.rs` = types + facade).

use super::jre::{Atom, Q};

/// shared for capture numbering.
pub fn group(b: &[char], mut i: usize, ng: &mut usize)
    -> Result<(Vec<Vec<Q>>, usize), String> {
    let mut alts = vec![];
    let mut cur = vec![];
    loop {
        let Some(&c) = b.get(i) else { return Err(crate::terr!("regex: unclosed '('", "regex : '(' non fermée")) };
        match c {
            ')' => {
                alts.push(cur);
                return Ok((alts, i + 1));
            }
            '|' => {
                alts.push(std::mem::take(&mut cur));
                i += 1;
            }
            '(' => {
                let cap = if b.get(i + 1..i + 3) == Some(&['?', ':']) {
                    i += 2;
                    0
                } else {
                    *ng += 1;
                    *ng
                };
                i += 1;
                let (sub, ni) = group(b, i, ng)?;
                i = ni;
                let (lo, hi, lazy, ni2) = super::jrep2::quant(&b, i)?;
                i = ni2;
                cur.push(Q { a: Atom::Grp(cap, sub), lo, hi, lazy });
            }
            _ => {
                let (a, ni) = atom(b, i)?;
                i = ni;
                let (lo, hi, lazy, ni2) = super::jrep2::quant(b, i)?;
                i = ni2;
                cur.push(Q { a, lo, hi, lazy });
            }
        }
    }
}

/// Simple atom (literal, `.`, `\x`, `[cls]`, `^`, `$`).
pub fn atom(b: &[char], i: usize) -> Result<(Atom, usize), String> {
    match b[i] {
        '.' => Ok((Atom::Any, i + 1)),
        '^' => Ok((Atom::Start, i + 1)),
        '$' => Ok((Atom::End, i + 1)),
        '\\' => esc(b, i),
        '[' => super::jrep2::cls(b, i),
        c => Ok((Atom::Ch(c), i + 1)),
    }
}

/// `\d\D\w\W\s\S\b\B\n\t\r…` → atom; `\k` literal otherwise.
pub(super) fn esc(b: &[char], i: usize) -> Result<(Atom, usize), String> {
    let Some(&c) = b.get(i + 1) else { return Err("regex : '\\' final".into()) };
    let a = match c {
        'd' => super::jrep2::cls_a(&[('0', '9')], false),
        'D' => super::jrep2::cls_a(&[('0', '9')], true),
        'w' => super::jrep2::cls_a(&[('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], false),
        'W' => super::jrep2::cls_a(&[('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], true),
        's' => super::jrep2::cls_a(&[(' ', ' '), ('\t', '\t'), ('\n', '\n'),
            ('\r', '\r'), ('\x0b', '\x0c')], false),
        'S' => super::jrep2::cls_a(&[(' ', ' '), ('\t', '\t'), ('\n', '\n'),
            ('\r', '\r'), ('\x0b', '\x0c')], true),
        'b' => Atom::Word(true),
        'B' => Atom::Word(false),
        'n' => Atom::Ch('\n'),
        't' => Atom::Ch('\t'),
        'r' => Atom::Ch('\r'),
        'x' => {
            let (c, e) = hex_at(b, i, 2)?;
            return Ok((Atom::Ch(c), e));
        }
        'u' => {
            let (c, e) = hex_at(b, i, 4)?;
            return Ok((Atom::Ch(c), e));
        }
        c => Atom::Ch(c),
    };
    Ok((a, i + 2))
}

/// `\xNN`/`\uNNNN` → char (n hex digits after the slash).
fn hex_at(b: &[char], i: usize, n: usize) -> Result<(char, usize), String> {
    let h: String = b.get(i + 2..i + 2 + n).unwrap_or(&[]).iter().collect();
    let v = u32::from_str_radix(&h, 16)
        .map_err(|_| crate::terr!("regex: invalid hex escape", "regex : escape hexadécimal invalide"))?;
    Ok((char::from_u32(v).unwrap_or('?'), i + 2 + n))
}
