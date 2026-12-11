//! Strings for `pytok.rs`: `scan_str` (r/b/f/u prefixes, triple
//! quotes, escapes → `pytoke.rs`) + découpe f-string `FPt::L`/`X`.
//! The `{expr[:spec][!conv]}` content: spec/conv dropped (pyast
//! drops them too); inner `{`/`}`/`"` count in depth.

use super::pytoke::esc;
use super::pytok::{FPt, T};
use super::pytoks::sub_lex;

/// `s` starting on a string → (token, consumed bytes).
/// r=brut, b=refusé (json.dumps casse pareil), f=f-string.
pub fn scan_str(s: &[u8]) -> Result<(T, usize), String> {
    let (mut i, mut raw, mut f) = (0usize, false, false);
    while i < s.len() && s[i].is_ascii_alphabetic() {
        match s[i].to_ascii_lowercase() {
            b'r' => raw = true,
            b'f' => f = true,
            b'b' => return Err(juv_rt::terr!("bytes not supported", "bytes non supporté")),
            _ => {}
        }
        i += 1;
    }
    let q = *s.get(i).ok_or(juv_rt::terr!("string unterminated", "chaîne non terminée"))?;
    let triple = s.get(i + 1) == Some(&q) && s.get(i + 2) == Some(&q);
    let (start, close) = if triple { (i + 3, 3) } else { (i + 1, 1) };
    i = start;
    let mut parts: Vec<FPt> = Vec::new();
    let mut lit = String::new();
    loop {
        if i >= s.len() {
            return Err(juv_rt::terr!("string unterminated", "chaîne non terminée"));
        }
        let c = s[i];
        if c == q
            && (!triple
                || (s.get(i + 1) == Some(&q) && s.get(i + 2) == Some(&q)))
        {
            i += close;
            break;
        }
        if f && c == b'{' && s.get(i + 1) == Some(&b'{') {
            lit.push('{');
            i += 2;
            continue;
        }
        if f && c == b'}' && s.get(i + 1) == Some(&b'}') {
            lit.push('}');
            i += 2;
            continue;
        }
        if f && c == b'{' {
            if !lit.is_empty() {
                parts.push(FPt::L(std::mem::take(&mut lit)));
            }
            let (ts, used) = fexpr(&s[i + 1..])?;
            i += 1 + used;
            parts.push(FPt::X(ts));
            continue;
        }
        i += esc(&s[i..], raw, &mut lit)?;
    }
    if !lit.is_empty() || parts.is_empty() {
        parts.push(FPt::L(lit));
    }
    if f {
        return Ok((T::Fs(parts), i));
    }
    match parts.into_iter().next() {
        Some(FPt::L(l)) => Ok((T::Str(l), i)),
        _ => unreachable!(),
    }
}

/// After an f-string's `{`: expr bound = `:`/`!`/`}` at
/// depth 0 → sub-lex `s[..end]`; spec/conv skipped to the
/// final `}`. Returns (expr tokens, bytes consumed incl. `}`).
fn fexpr(s: &[u8]) -> Result<(Vec<T>, usize), String> {
    let (mut i, mut depth) = (0usize, 0usize);
    let end = loop {
        match s.get(i) {
            None => return Err(juv_rt::terr!("f-string : `}}` missing", "f-string : `}}` manquant")),
            Some(b'"' | b'\'') => i += scan_str(&s[i..])?.1,
            Some(b'(' | b'[' | b'{') => {
                depth += 1;
                i += 1;
            }
            Some(b')' | b']') => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            Some(b'}') if depth == 0 => break i,
            Some(b'}') => {
                depth -= 1;
                i += 1;
            }
            Some(b':' | b'!') if depth == 0 => break i,
            Some(_) => i += 1,
        }
    };
    let (ts, _) = sub_lex(
        std::str::from_utf8(&s[..end]).map_err(|_| "utf8")?,
    )?;
    let mut j = end;
    if matches!(s.get(j), Some(b':' | b'!')) {
        let mut d = 0usize;
        j += 1;
        loop {
            match s.get(j) {
                None => return Err(juv_rt::terr!("f-string : `}}` missing", "f-string : `}}` manquant")),
                Some(b'"' | b'\'') => j += scan_str(&s[j..])?.1,
                Some(b'{') => {
                    d += 1;
                    j += 1;
                }
                Some(b'}') if d == 0 => {
                    j += 1;
                    return Ok((ts, j));
                }
                Some(b'}') => {
                    d -= 1;
                    j += 1;
                }
                Some(_) => j += 1,
            }
        }
    }
    Ok((ts, j + 1))
}
