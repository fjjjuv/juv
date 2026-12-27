//! Julia lexer v0 (T3) — `Vec<jsl::T>` (same tokens as JS/Lua).
//! `#` commentaire ligne, `#= … =#` bloc (imbriqué), idents
//! `[A-Za-z_][\w!]*` (`push!`), `'` char, `.5` nombre, `.+` ops
//! point (broadcast → plain op v0), `//`→`Div` at parse.

use super::jsl::T;

const OPS: &[&str] = &[
    "===", "!==", "//=", "...", "..", ".==", ".!=", ".<=", ".>=", ".+",
    ".-", ".*", "./", ".^", ".<", ".>", "==", "!=", "<=", ">=", "&&",
    "||", "+=", "-=", "*=", "/=", "%=", "^=", "//", "->", "=>", "::",
];

fn op1(c: u8) -> Option<&'static str> {
    Some(match c {
        b'=' => "=", b'+' => "+", b'-' => "-", b'*' => "*", b'/' => "/",
        b'%' => "%", b'!' => "!", b'~' => "~", b'<' => "<", b'>' => ">",
        b'&' => "&", b'|' => "|", b'^' => "^", b'?' => "?", b':' => ":",
        b',' => ",", b';' => ";", b'$' => "$", b'@' => "@", b'.' => ".",
        _ => return None,
    })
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
                if b.get(i + 1) == Some(&b'=') {
                    let (mut d, mut j) = (1, i + 2); // #= imbriqué
                    while j + 1 < b.len() && d > 0 {
                        if &b[j..j + 2] == b"#=" {
                            d += 1;
                            j += 2;
                        } else if &b[j..j + 2] == b"=#" {
                            d -= 1;
                            j += 2;
                        } else {
                            j += 1;
                        }
                    }
                    i = j;
                } else {
                    while i < b.len() && b[i] != b'\n' {
                        i += 1;
                    }
                }
            }
            b'0'..=b'9' => {
                let mut j = i;
                t.push(super::clx2::num(src, &mut j)?);
                i = j;
            }
            b'.' if b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) => {
                let mut j = i;
                t.push(super::clx2::num(src, &mut j)?);
                i = j;
            }
            b'"' | b'\'' => {
                // `x'` (adjoint) après une valeur → refus clair (v0).
                if b[i] == b'\''
                    && matches!(t.last(),
                        Some(T::Id(_) | T::Num(_) | T::Str(_)
                            | T::P(b')' | b']')))
                {
                    return Err(juv_rt::terr!(
                        "adjoint `'` (transpose) not supported (v0)",
                        "adjoint `'` (transposée) non supporté (v0)"));
                }
                let (s, j) = super::jlx2::str(b, i)?;
                t.push(T::Str(s));
                i = j;
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => {
                let mut j = i + 1;
                while j < b.len()
                    && (b[j].is_ascii_alphanumeric() || matches!(b[j], b'_' | b'!'))
                {
                    j += 1;
                }
                t.push(T::Id(src[i..j].to_string()));
                i = j;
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
                        None if matches!(c, b'(' | b')' | b'[' | b']' | b'{' | b'}') => {
                            t.push(T::P(c));
                            i += 1;
                        }
                        None => {
                            return Err(juv_rt::terr!("character '{}' not supported", "caractère '{}' non supporté", c as char))
                        }
                    }
                }
            }
        }
    }
    t.push(T::Eof);
    Ok(t)
}


