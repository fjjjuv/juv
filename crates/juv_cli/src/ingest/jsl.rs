//! JS lexer (X2 v0) — tokens for `jsp`/`jse`: idents/keywords,
//! numbers, `'…'`/`"…"` strings, `` `…${…}… `` templates,
//! multi-char ops (longest match). `Nl` marks line ends
//! (simplified ASI on the parser side); `//` and `/* */` skipped.
//! Strings and templates: `jls.rs`.

#[derive(Debug, Clone, PartialEq)]
pub enum T {
    Id(String),
    Num(f64),
    Str(String),
    Tpl(Vec<Pt>),
    Re(String, String), // `/pat/flags` — disambiguation `jslr::re_ok`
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
        } else if c == b'/'
            && super::jslr::re_ok(v.iter().rev().find(|t| **t != T::Nl))
        {
            let (pat, fl) = super::jslr::re_scan(b, &mut i)?;
            v.push(T::Re(pat, fl));
        } else if c == b'\'' || c == b'"' {
            v.push(T::Str(super::jls::quoted(b, &mut i, c)?));
        } else if c == b'`' {
            v.push(super::jls::tpl(b, &mut i)?);
        } else if c.is_ascii_alphabetic() || c == b'_' || c == b'$'
            || (c == b'#' && b.get(i + 1).is_some_and(|d|
                d.is_ascii_alphabetic() || *d == b'_'))
        {
            // `#x` privé de classe → `_p_x` (mangle).
            let priv_ = c == b'#';
            i += priv_ as usize;
            let st = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') {
                i += 1;
            }
            let n = std::str::from_utf8(&b[st..i]).unwrap();
            v.push(T::Id(if priv_ { format!("_p_{n}") } else { n.into() }));
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            v.push(super::jsl2::num(b, &mut i)?);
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
            return Err(juv_rt::terr!("character unexpected '{}'", "caractère inattendu '{}'", c as char));
        }
    }
    v.push(T::Eof);
    Ok(v)
}

/// Ligne 1-base du jeton `i` (compte les `Nl` avant).
pub fn line(t: &[T], i: usize) -> usize {
    1 + t[..i.min(t.len())].iter().filter(|x| matches!(x, T::Nl)).count()
}

/// Jeton → forme lisible dans les messages (`Id("end")` → `end`).
pub fn disp(t: &T) -> String {
    match t {
        T::Id(s) => s.clone(),
        T::Num(x) => x.to_string(),
        T::Str(s) => format!("\"{s}\""),
        T::Op(o) => o.to_string(),
        T::P(c) => (*c as char).to_string(),
        T::Nl => "newline".into(),
        T::Eof => "fin de fichier".into(),
        T::Re(p, f) => format!("/{p}/{f}"),
        T::Tpl(_) => "`…`".into(),
    }
}

/// Erreur → préfixée `{ligne}: ` sauf si déjà localisée en amont.
pub fn lerr(t: &[T], i: usize, e: String) -> String {
    let done = e.split_once(':').is_some_and(|(n, _)| {
        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
    });
    if done { e } else { format!("{}: {}", line(t, i), e) }
}
