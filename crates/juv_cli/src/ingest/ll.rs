//! Lexer Lua (X3 v0) → `jsl::T` : idents/mots-clés, nombres,
//! `'…'`/`"…"`/`[[…]]` strings; `--…`/`--[[…]]` comments;
//! longest-match ops (`...`, `..`, `//`, `<<`, `>>`, `==`,
//! `~=`, `<=`, `>=`, `::`). `Nl` per line; strings/numbers in
//! `ll2.rs`. Keywords = `Id` (kw() on the parser side).

use super::jsl::T;
use super::ll2::{long_open, long_str, num, short_str};

/// Ident ou token ; `None` → commentaire consommé (reculer).
fn one(b: &[u8], i: usize) -> Result<(T, usize), String> {
    let c = b[i];
    if c.is_ascii_alphabetic() || c == b'_' {
        let st = i;
        let mut j = i;
        while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
            j += 1;
        }
        return Ok((T::Id(std::str::from_utf8(&b[st..j]).unwrap().into()), j));
    }
    if c.is_ascii_digit()
        || (c == b'.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
    {
        return num(b, i);
    }
    if c == b'\'' || c == b'"' {
        let (s, e) = short_str(b, c, i)?;
        return Ok((T::Str(s), e));
    }
    if long_open(b, i).is_some() {
        let (s, e) = long_str(b, i)?;
        return Ok((T::Str(s), e));
    }
    if b[i..].starts_with(b"...") {
        return Ok((T::Op("..."), i + 3));
    }
    const OP2: &[(&[u8; 2], &str)] = &[
        (b"..", ".."), (b"//", "//"), (b"<<", "<<"), (b">>", ">>"),
        (b"==", "=="), (b"~=", "~="), (b"<=", "<="), (b">=", ">="),
        (b"::", "::"),
    ];
    if let Some((_, o)) = OP2.iter().find(|(p, _)| b[i..].starts_with(*p)) {
        return Ok((T::Op(o), i + 2));
    }
    if matches!(c, b'{' | b'}' | b'[' | b']') {
        return Ok((T::P(c), i + 1));
    }
    const OP1: &[(&str, u8)] = &[
        ("+", b'+'), ("-", b'-'), ("*", b'*'), ("/", b'/'), ("%", b'%'),
        ("^", b'^'), ("#", b'#'), ("&", b'&'), ("|", b'|'), ("<", b'<'),
        (">", b'>'), ("=", b'='), ("(", b'('), (")", b')'), ("~", b'~'),
        (":", b':'), (";", b';'), (",", b','), (".", b'.'),
    ];
    match OP1.iter().find(|(_, x)| *x == c) {
        Some((o, _)) => Ok((T::Op(o), i + 1)),
        _ => Err(juv_rt::terr!("character unexpected '{}'", "caractère inattendu '{}'", c as char)),
    }
}

pub fn lex(src: &str) -> Result<Vec<T>, String> {
    let b = src.as_bytes();
    let (mut i, mut v, mut nl) = (0usize, vec![], false);
    while i < b.len() {
        let c = b[i];
        nl |= c == b'\n';
        if matches!(c, b'\n' | b'\r' | b' ' | b'\t') {
            i += 1;
            continue;
        }
        if nl && !v.is_empty() {
            v.push(T::Nl);
        }
        nl = false;
        if c == b'-' && b.get(i + 1) == Some(&b'-') {
            i += 2;
            if long_open(b, i).is_some() {
                i = long_str(b, i)?.1;
            } else {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            continue;
        }
        let (t, e) = one(b, i)?;
        v.push(t);
        i = e;
    }
    v.push(T::Eof);
    Ok(v)
}
