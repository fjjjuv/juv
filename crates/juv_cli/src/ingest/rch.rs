//! Helpers `P` : `attrs` (`#[…]`/`#![…]` sautés) et `skip_bal`
//! (bloc `(`/`[`/`{` équilibré).

use super::jsl::T;
use super::rc::P;

/// `#[…]` / `#![…]` — attributs sautés (n fois).
pub(crate) fn attrs(p: &mut P) {
    loop {
        p.nl();
        if !p.at_op("#") {
            return;
        }
        p.i += 1;
        if p.at_op("!") {
            p.i += 1;
        }
        let _ = skip_bal(p, b'[');
    }
}

/// Skips a balanced block from the current `open`;
/// returns the index of the `close`.
pub(crate) fn skip_bal(p: &mut P, open: u8) -> Result<usize, String> {
    let close = match open {
        b'(' => b')',
        b'[' => b']',
        _ => b'}',
    };
    p.p(open)?;
    let (mut d, mut k) = (1usize, p.i);
    while k < p.t.len() {
        match p.t[k] {
            T::P(c) if c == open => d += 1,
            T::P(c) if c == close => {
                d -= 1;
                if d == 0 {
                    p.i = k + 1;
                    p.nl();
                    return Ok(k);
                }
            }
            _ => {}
        }
        k += 1;
    }
    Err(juv_rt::terr!("unclosed `{{}}` block", "bloc `{{}}` non fermé"))
}
