//! Lexer JS (X2 v0) — tokens pour `jsp`/`jse` : idents/mots-clés,
//! nombres, chaînes `'…'`/`"…"`, gabarits `` `…${…}… ``, ops
//! multi-caractères (match le plus long). `Nl` marque les fins de
//! ligne (ASI simplifié côté parser) ; `//` et `/* */` ignorés.
//! Chaînes et gabarits : `jls.rs`.

#[derive(Debug, Clone, PartialEq)]
pub enum T {
    Id(String),
    Num(f64),
    Str(String),
    Tpl(Vec<Pt>),
    Op(&'static str),
    P(u8),
    Nl,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pt {
    Tx(Vec<u8>),
    Ex(Vec<T>),
}

const OPS: &[&str] = &[
    ">>>=", "===", "!==", "**=", "<<=", ">>=", ">>>", "??=", "...", "==", "!=",
    "&&=", "||=",
    "<=", ">=", "&&", "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=",
    "&=", "|=", "^=", "**", "<<", ">>", "=>",
];

fn op1(c: u8) -> &'static str {
    match c {
        b'=' => "=", b'+' => "+", b'-' => "-", b'*' => "*", b'/' => "/",
        b'%' => "%", b'!' => "!", b'~' => "~", b'<' => "<", b'>' => ">",
        b'&' => "&", b'|' => "|", b'^' => "^", b'?' => "?", b':' => ":",
        b'.' => ".", b',' => ",", b';' => ";",
        _ => " ",
    }
}

fn num(b: &[u8], i: &mut usize) -> Result<T, String> {
    let st = *i;
    if b[*i] == b'0' && matches!(b.get(*i + 1), Some(b'x') | Some(b'X')) {
        *i += 2;
        let h = *i;
        while *i < b.len() && b[*i].is_ascii_hexdigit() {
            *i += 1;
        }
        let t = std::str::from_utf8(&b[h..*i]).map_err(|_| "hex")?;
        let v = u128::from_str_radix(t, 16).map_err(|_| "hex invalide")?;
        return Ok(T::Num(v as f64));
    }
    while b.get(*i).is_some_and(|c| c.is_ascii_digit()) {
        *i += 1;
    }
    if b.get(*i) == Some(&b'.') && b.get(*i + 1).is_some_and(|c| c.is_ascii_digit()) {
        *i += 1;
        while b.get(*i).is_some_and(|c| c.is_ascii_digit()) {
            *i += 1;
        }
    }
    if matches!(b.get(*i), Some(b'e') | Some(b'E')) {
        *i += 1;
        if matches!(b.get(*i), Some(b'+') | Some(b'-')) {
            *i += 1;
        }
        while b.get(*i).is_some_and(|c| c.is_ascii_digit()) {
            *i += 1;
        }
    }
    let t = std::str::from_utf8(&b[st..*i]).map_err(|_| "num")?;
    Ok(T::Num(t.parse().map_err(|_| format!("nombre '{t}'"))?))
}

pub fn lex(src: &str) -> Result<Vec<T>, String> {
    let b = src.as_bytes();
    let (mut v, mut i) = (Vec::new(), 0usize);
    while i < b.len() {
        let c = b[i];
        if c == b' ' || c == b'\t' || c == b'\r' {
            i += 1;
        } else if c == b'\n' {
            v.push(T::Nl);
            i += 1;
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i += 2;
        } else if c == b'\'' || c == b'"' {
            v.push(T::Str(super::jls::quoted(b, &mut i, c)?));
        } else if c == b'`' {
            v.push(super::jls::tpl(b, &mut i)?);
        } else if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
            let st = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') {
                i += 1;
            }
            v.push(T::Id(std::str::from_utf8(&b[st..i]).unwrap().into()));
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            v.push(num(b, &mut i)?);
        } else if let Some(op) = OPS.iter().find(|op| src[i..].starts_with(**op)) {
            v.push(T::Op(op));
            i += op.len();
        } else if matches!(c, b'(' | b')' | b'[' | b']' | b'{' | b'}') {
            v.push(T::P(c));
            i += 1;
        } else if op1(c) != " " {
            v.push(T::Op(op1(c)));
            i += 1;
        } else {
            return Err(format!("caractère inattendu '{}'", c as char));
        }
    }
    v.push(T::Eof);
    Ok(v)
}
