//! Lexer Elixir (T3-BEAM) → `Vec<jsl::T>`. `#` commentaire,
//! idents `[a-z_][a-z0-9_?!]*` + modules `A.b`, atomes `:n`,
//! nombres `1_000`/`0x`/`0b`/`0o`/`?a`, `..`/`//` ranges,
//! `|>`/`->`/`=>`/`::`/`===`/`!==`/`<>`/`++`/`--`/`^`/`&`/`@`.

use super::jsl::T;

const OPS: &[&str] = &[
    "!==", "===", "..", "//", "|>", "->", "=>", "::", "==", "!=",
    "<=", ">=", "&&", "||", "<>", "++", "--", "<<<", ">>>", "~~~",
    "\\\\", "<-",
];

fn op1(c: u8) -> Option<&'static str> {
    Some(match c {
        b'+' => "+", b'-' => "-", b'*' => "*", b'/' => "/", b'<' => "<",
        b'>' => ">", b'=' => "=", b'!' => "!", b'?' => "?", b'|' => "|",
        b'&' => "&", b'^' => "^", b'@' => "@", b'.' => ".", b'%' => "%",
        b'~' => "~", b',' => ",", b';' => ";", b':' => ":",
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
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'0'..=b'9' => t.push(super::elx2::num(src, &mut i)?),
            b'?' if b.get(i + 1).is_some_and(|c| c.is_ascii_alphanumeric())
                => t.push(super::elx2::num(src, &mut i)?),
            b'"' | b'\'' => t.push(T::Str(super::jls::quoted(b, &mut i, c)?)),
            b':' if b.get(i + 1).is_some_and(|&c| {
                c.is_ascii_alphabetic()
                    || matches!(c, b'_' | b'"' | b'\'')
            }) => t.push(super::elx2::atom(src, &mut i)?),
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => {
                let mut j = i;
                while j < b.len()
                    && (b[j].is_ascii_alphanumeric()
                        || matches!(b[j], b'_' | b'?' | b'!'))
                {
                    j += 1;
                }
                t.push(T::Id(src[i..j].to_string()));
                i = j;
            }
            b'(' | b')' | b'{' | b'}' | b'[' | b']' => {
                t.push(T::P(c));
                i += 1;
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
