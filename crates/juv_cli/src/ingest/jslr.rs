//! Scan `/pat/flags` pour `jsl::lex` — `/` ambigu : regex si le
//! token précédent n'est pas un opérande (début, opérateur,
//! `(`/`[`/`{`, mot-clé attendant une expression) ; division sinon.

use super::jsl::T;

/// `/` peut ouvrir une regex après : rien, `Nl`, un opérateur,
/// `(`/`[`/`{`, ou un mot-clé de position-expression.
pub fn re_ok(prev: Option<&T>) -> bool {
    match prev {
        None | Some(T::Nl) | Some(T::Op(_)) | Some(T::Eof) => true,
        Some(T::P(c)) => matches!(*c, b'(' | b'[' | b'{'),
        Some(T::Id(id)) => matches!(
            id.as_str(),
            "return" | "typeof" | "case" | "in" | "of" | "new"
                | "delete" | "void" | "else" | "do" | "instanceof"
                | "throw" | "yield" | "await"
        ),
        _ => false,
    }
}

/// Lit `/…/flags` (`i` pointe sur le `/`) → `(pat, flags)`.
/// `\` échappe, `[…]` protège les `/` internes.
pub fn re_scan(b: &[u8], i: &mut usize) -> Result<(String, String), String> {
    *i += 1;
    let st = *i;
    let mut inclass = false;
    while let Some(&c) = b.get(*i) {
        match c {
            b'\\' => *i += 2,
            b'[' => {
                inclass = true;
                *i += 1;
            }
            b']' => {
                inclass = false;
                *i += 1;
            }
            b'/' if !inclass => {
                let pat = std::str::from_utf8(&b[st..*i])
                    .map_err(|_| "regex : utf8")?
                    .to_string();
                *i += 1;
                let fs = *i;
                while b.get(*i).is_some_and(|c| c.is_ascii_alphabetic()) {
                    *i += 1;
                }
                let fl = std::str::from_utf8(&b[fs..*i])
                    .map_err(|_| "regex : flags")?
                    .to_string();
                return Ok((pat, fl));
            }
            b'\n' => return Err("regex : '/' non fermée".into()),
            _ => *i += 1,
        }
    }
    Err("regex : '/' non fermée".into())
}
