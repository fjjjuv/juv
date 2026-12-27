//! JS cursor, part 3 (`jsj::P`) — matching opérateur/ponctuation
//! (`at_op`/`op`, `at_p`/`p`, `open`/`close` + compteur `([{`)
//! et frontières de statements (`skip_line`/`semi`/`boundary`,
//! ASI simplifié). Extraits `jsj`/`jsj2` (≤150).

use super::jsj::P;
use super::jsl::T;

impl P {
    pub fn at_op(&self, s: &str) -> bool {
        matches!(self.peek(), T::Op(x) if *x == s)
    }
    pub fn op(&mut self, s: &str) -> Result<(), String> {
        if self.at_op(s) {
            self.i += 1;
            Ok(())
        } else {
            Err(juv_rt::terr!("'{s}' expected (got {:?})", "'{s}' attendu (vu {:?})", self.peek()))
        }
    }
    pub fn at_p(&self, c: u8) -> bool {
        matches!(self.peek(), T::P(x) if *x == c)
    }
    pub fn p(&mut self, c: u8) -> Result<(), String> {
        if self.at_p(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(juv_rt::terr!("'{}' expected (got {:?})", "'{}' attendu (vu {:?})", c as char, self.peek()))
        }
    }
    /// `(` or `[` in expression position: inner `Nl`s
    /// become invisible until the close.
    pub fn open(&mut self, c: u8) -> Result<(), String> {
        self.p(c)?;
        self.dp += 1;
        self.nl();
        Ok(())
    }
    pub fn close(&mut self, c: u8) -> Result<(), String> {
        self.nl();
        self.dp -= 1;
        self.p(c)
    }
}

/// Skips to end of line (non-declaration import/export).
pub fn skip_line(p: &mut P) {
    while !matches!(p.peek(), T::Nl | T::Eof | T::P(b'}')) {
        p.i += 1;
    }
}

/// `Nl`/empty `;` between statements (`file`/`suite`/case body).
pub fn semi(p: &mut P) {
    p.nl();
    while p.at_op(";") {
        p.i += 1;
        p.nl();
    }
}

/// `;` or line break required between statements (called after
/// each `stmt`) — also accepts an `Nl` eaten on the surface by
/// `nl()` (`saw_nl`), then consumes it.
pub fn boundary(p: &mut P) -> Result<(), String> {
    // `}` backwards: a compound (if/for/fn) ends itself,
    // `} stmt` on the same line is valid JS (ASI).
    let closed = p.i > 0 && matches!(p.t.get(p.i - 1), Some(T::P(b'}')));
    let ok = closed
        || p.saw_nl
        || matches!(p.peek(), T::Nl | T::Eof | T::P(b'}') | T::Op(";"));
    p.saw_nl = false;
    if ok {
        Ok(())
    } else {
        Err(juv_rt::terr!("end of statement expected, got {:?}", "fin de statement attendue, vu {:?}", p.peek()))
    }
}
