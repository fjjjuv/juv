//! Token bodies for `pytok.rs`: words/prefixes, numbers,
//! operators, strings (single/triple, r/b/f/u prefixes),
//! f-string split into `FPt::L`/`FPt::X` (sub-lexed).

use super::pytok::{Lx, T};
use super::pytokf::scan_str;

/// Lexes a fragment without indent (`{...}` f-string inside —
/// already bounded by `pytokf::fexpr`). Returns (tokens, bytes read).
pub fn sub_lex(s: &str) -> Result<(Vec<T>, usize), String> {
    let mut lx = Lx {
        b: s.as_bytes(), i: 0, out: Vec::new(),
        inds: vec![0], depth: 0, bol: false, pend_nl: false,
    };
    while lx.i < lx.b.len() {
        lx.sp();
        if lx.i >= lx.b.len() {
            break;
        }
        lx.tok()?;
    }
    Ok((lx.out, lx.i))
}

impl Lx<'_> {
    /// One token: word, number, string or operator.
    pub fn tok(&mut self) -> Result<(), String> {
        let c = self.b[self.i];
        if c == b'_' || c.is_ascii_alphabetic() {
            return self.word();
        }
        if c.is_ascii_digit()
            || (c == b'.'
                && self.b.get(self.i + 1).is_some_and(u8::is_ascii_digit))
        {
            return self.num();
        }
        if c == b'"' || c == b'\'' {
            let (t, n) = scan_str(&self.b[self.i..])?;
            self.i += n;
            self.out.push(t);
        } else {
            self.op()?;
        }
        Ok(())
    }

    /// Ident/keyword, or string prefix (r/f/b/u ≤ 2 chars).
    fn word(&mut self) -> Result<(), String> {
        let t0 = self.i;
        while self.i < self.b.len()
            && (self.b[self.i] == b'_' || self.b[self.i].is_ascii_alphanumeric())
        {
            self.i += 1;
        }
        let w = &self.b[t0..self.i];
        if w.iter().all(|c| matches!(c, b'r' | b'R' | b'f' | b'F' | b'b' | b'B' | b'u' | b'U'))
            && w.len() <= 2
            && matches!(self.b.get(self.i), Some(b'"' | b'\''))
        {
            let (t, n) = scan_str(&self.b[t0..])?;
            self.i = t0 + n;
            self.out.push(t);
        } else {
            self.out.push(T::Id(
                std::str::from_utf8(w).map_err(|_| "utf8")?.into(),
            ));
        }
        Ok(())
    }

}
