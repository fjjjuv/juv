//! Lexer Rust → `jsl::T`. `//`/`/* */` (imbriqués !), `r"…"`/
//! `r#"…"#`/`b"…"`/`br"…"`, `'x'` char vs `'a` lifetime →
//! `T::Id("'a")` (marker, the parser refuses labels/lifetimes),
//! suffixes numériques (`i32`/`u64`/`f64`…), `::` `=>` `..=` `..`
//! `->`, `#` for attributes.

use super::jsl::T;
use juv_eval::json_parse::Json;

const OPS: &[&str] = &[
    "<<=", ">>=", "..=", "+=", "-=", "*=", "/=", "%=", "&=", "|=",
    "^=", "==", "!=", "<=", ">=", "&&", "||", "<<", ">>", "->", "=>",
    "::", "..",
];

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
            let mut d = 1usize;
            while i + 1 < b.len() && d > 0 {
                if b[i] == b'/' && b[i + 1] == b'*' {
                    d += 1;
                    i += 2;
                } else if b[i] == b'*' && b[i + 1] == b'/' {
                    d -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if d > 0 {
                return Err(juv_rt::terr!("unclosed `/*` comment", "commentaire `/*` non fermé"));
            }
        } else if str_prefix(b, i) {
            v.push(T::Str(super::rlx2::raw(src, &mut i)?));
        } else if c == b'b' && b.get(i + 1) == Some(&b'\'') {
            v.push(T::Num(super::rlx2::byte(src, &mut i)?));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let j = i;
            while i < b.len()
                && (b[i].is_ascii_alphanumeric() || b[i] == b'_')
            {
                i += 1;
            }
            v.push(T::Id(src[j..i].to_string()));
        } else if c == b'\'' {
            if b.get(i + 1) == Some(&b'\\')
                || b.get(i + 2) == Some(&b'\'')
            {
                v.push(T::Str(super::rlx2::chr(src, &mut i)?));
            } else {
                i += 1;
                let j = i;
                while i < b.len()
                    && (b[i].is_ascii_alphanumeric() || b[i] == b'_')
                {
                    i += 1;
                }
                v.push(T::Id(format!("'{}", &src[j..i])));
            }
        } else if c.is_ascii_digit() {
            v.push(super::rlx2::num(src, &mut i)?);
        } else if c == b'"' {
            v.push(T::Str(super::clx2::string(src, &mut i, b'"')?));
        } else if let Some(op) = OPS.iter().find(|o| src[i..].starts_with(**o)) {
            v.push(T::Op(op));
            i += op.len();
        } else if b"()[]{}".contains(&c) {
            v.push(T::P(c));
            i += 1;
        } else if let Some(k) =
            b";,.:?~!+-*/%<>=&|^#".iter().position(|&x| x == c)
        {
            v.push(T::Op(&";,.:?~!+-*/%<>=&|^#"[k..k + 1]));
            i += 1;
        } else {
            return Err(juv_rt::terr!(
                "Rust lexer: unexpected character `{}`", "lexer Rust : caractère inattendu `{}`",
                c as char
            ));
        }
    }
    v.push(T::Eof);
    Ok(v)
}

/// `r"…"` `r#"…"#` `b"…"` `br"…"` `br#"…"#` — string prefixes.
fn str_prefix(b: &[u8], i: usize) -> bool {
    let s: String = (i..i + 4)
        .filter_map(|k| b.get(k))
        .map(|c| *c as char)
        .collect();
    let s = s.trim_end_matches('\0');
    for p in ["br#", "br\"", "b\"", "r#", "r\""] {
        if s.starts_with(p) {
            return true;
        }
    }
    false
}

/// `Json::Num` → `Const` node — re-export of the C helper.
pub fn jnc(x: f64) -> Json {
    super::clx::jnc(x)
}
