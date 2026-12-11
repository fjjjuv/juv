//! Lexer R v0 (T3) → `Vec<jsl::T>`. `#` commentaire, idents
//! `[A-Za-z.][A-Za-z0-9._]*` (`a.b` légal, `.5` = nombre), ops
//! `<-`/`<<-`/`->`/`->>`, `%x%` customs (`%in%`/`%%`/`%/%`/
//! `%*%`), `[[`/`]]`, `|>`, `$`/`@`/`~`, backticks `` `x` ``.

use super::jsl::T;

const OPS: &[&str] = &[
    "<<-", "->>", ":::", "<-", "->", "<=", ">=", "==", "!=", "&&",
    "||", "|>", "::", "[[", "]]",
];

fn op1(c: u8) -> Option<&'static str> {
    Some(match c {
        b'+' => "+", b'-' => "-", b'*' => "*", b'/' => "/", b'^' => "^",
        b'<' => "<", b'>' => ">", b'=' => "=", b'!' => "!", b'~' => "~",
        b'?' => "?", b'|' => "|", b'&' => "&", b':' => ":", b'$' => "$",
        b'@' => "@", b',' => ",", b';' => ";",
        _ => return None,
    })
}

/// `%…%` → Op conservé (`%in%`, `%%`, `%/%`, `%*%`, `%o%`…).
fn custom_op(src: &str, i: &mut usize) -> Result<T, String> {
    let rest = &src[*i..];
    match rest[1..].find('%') {
        Some(k) => {
            // intentional leak: `T::Op` wants a `&'static str`
            // (pattern jlx OPS — ops customs illimités).
            let o: &'static str = Box::leak(rest[..k + 2].into());
            *i += k + 2;
            Ok(T::Op(o))
        }
        None => Err(juv_rt::terr!("`%…%` unclosed", "`%…%` non fermé")),
    }
}

pub fn lex(src: &str) -> Result<Vec<T>, String> {
    let b = src.as_bytes();
    let (mut i, mut t) = (0, Vec::new());
    while i < b.len() {
        let c = b[i];
        match c {
            b' ' | b'\t' | b'\r' => i += 1,
            b'\n' => {
                t.push(T::Nl);
                i += 1;
            }
            b'#' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'0'..=b'9' => {
                let mut j = i;
                t.push(super::clx2::num(src, &mut j)?);
                if b.get(j) == Some(&b'i') || b.get(j) == Some(&b'L') {
                    j += 1; // `1i` imaginaire / `1L` — suffixe effacé (v0)
                }
                i = j;
            }
            b'.' if b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) => {
                let mut j = i;
                t.push(super::clx2::num(src, &mut j)?);
                i = j;
            }
            b'"' | b'\'' => t.push(T::Str(super::jls::quoted(b, &mut i, c)?)),
            b'`' => t.push(T::Id(super::jls::quoted(b, &mut i, b'`')?)),
            b'A'..=b'Z' | b'a'..=b'z' | b'.' => {
                let mut j = i;
                while j < b.len()
                    && (b[j].is_ascii_alphanumeric()
                        || matches!(b[j], b'_' | b'.'))
                {
                    j += 1;
                }
                t.push(T::Id(src[i..j].to_string()));
                i = j;
            }
            b'%' => t.push(custom_op(src, &mut i)?),
            b'(' | b')' | b'{' | b'}' => {
                t.push(T::P(c));
                i += 1;
            }
            b'[' | b']' => {
                let mut hit = false;
                for o in ["[[", "]]"] {
                    if src[i..].starts_with(o) {
                        t.push(T::Op(o));
                        i += 2;
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    t.push(T::P(c));
                    i += 1;
                }
            }
            _ => {
                let mut ok = false;
                for o in OPS {
                    if src[i..].starts_with(o) {
                        t.push(T::Op(o));
                        i += o.len();
                        ok = true;
                        break;
                    }
                }
                if !ok {
                    match op1(c) {
                        Some(o) => {
                            t.push(T::Op(o));
                            i += 1;
                        }
                        None => {
                            return Err(juv_rt::terr!(
                                "character '{}' not supported", "caractère '{}' non supporté",
                                c as char
                            ))
                        }
                    }
                }
            }
        }
    }
    t.push(T::Eof);
    Ok(t)
}
