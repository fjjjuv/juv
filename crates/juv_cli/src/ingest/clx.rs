//! Lexer C — réutilise `jsl::T`. Préprocesseur v0 : lignes `#`
//! ignorées ; `#define N <num>` collecté → `Id(N)`→`Num`.
//! `->` op ; suffixes numériques `uUlLfF` ignorés ; `//` `/* */` ;
//! `"…"` strings + `'…'` characters (common escapes).

use super::jsl::T;
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

/// Preprocesses `src`: strips `#` lines, applies `#define`s
/// numériques (substitués au lexage).
fn prep(src: &str) -> (String, BTreeMap<String, f64>) {
    let mut out = String::with_capacity(src.len());
    let mut defs = BTreeMap::new();
    for ln in src.lines() {
        let t = ln.trim_start();
        if let Some(d) = t.strip_prefix('#') {
            let d = d.trim_start();
            if let Some(r) = d.strip_prefix("define") {
                let r = r.trim();
                let (n, v) = r.split_once(char::is_whitespace)
                    .unwrap_or((r, "1"));
                if let Ok(x) = v.trim().parse::<f64>() {
                    defs.insert(n.to_string(), x);
                }
            }
        } else {
            out.push_str(ln);
        }
        out.push('\n');
    }
    (out, defs)
}

const OPS: &[&str] = &[
    "<<=", ">>=", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=",
    "^=", "->", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>",
];

pub fn lex(src: &str) -> Result<Vec<T>, String> {
    let (s, defs) = prep(src);
    let b = s.as_bytes();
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
            i = (i + 2).min(b.len());
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let j = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let w = &s[j..i];
            if let Some(x) = defs.get(w) {
                v.push(T::Num(*x));
            } else {
                v.push(T::Id(w.to_string()));
            }
        } else if c.is_ascii_digit()
            || (c == b'.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            v.push(super::clx2::num(&s, &mut i)?);
        } else if c == b'"' || c == b'\'' {
            v.push(T::Str(super::clx2::string(&s, &mut i, c)?));
        } else if let Some(op) = OPS.iter().find(|o| s[i..].starts_with(**o)) {
            v.push(T::Op(op));
            i += op.len();
        } else if b"()[]{}".contains(&c) {
            v.push(T::P(c));
            i += 1;
        } else if let Some(k) =
            b";,.:?~!+-*/%<>=&|^".iter().position(|&x| x == c)
        {
            v.push(T::Op(&";,.:?~!+-*/%<>=&|^"[k..k + 1]));
            i += 1;
        } else {
            return Err(juv_rt::terr!("C lexer: unexpected character `{}`", "lexer C : caractère inattendu `{}`", c as char));
        }
    }
    v.push(T::Eof);
    Ok(v)
}

/// `Json::Num` → `Const` node (for bounds, array inits).
pub fn jnc(x: f64) -> Json {
    super::jsj::obj("Const", &[("v", Json::Num(x))])
}
