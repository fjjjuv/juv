//! Parseur R v0 (T3) → Json AST-Python. Blocs `{…}` (ou stmt
//! single); `Nl`/`;` separate stmts; `else` may follow
//! a `}` on the next line. Exprs `rrpe`, stmts `rrps`.

use super::jsl::T;
use juv_eval::json_parse::Json;

pub struct P {
    pub t: Vec<T>,
    pub i: usize,
}

impl P {
    pub fn peek(&self) -> &T {
        self.t.get(self.i).unwrap_or(&T::Eof)
    }
    /// Looks `n` tokens ahead skipping `Nl`s.
    pub fn at(&self, n: usize) -> &T {
        let (mut j, mut k) = (self.i, n);
        loop {
            while matches!(self.t.get(j), Some(T::Nl)) {
                j += 1;
            }
            if k == 0 {
                return self.t.get(j).unwrap_or(&T::Eof);
            }
            k -= 1;
            j += 1;
        }
    }
    pub fn bump(&mut self) -> T {
        let t = self.peek().clone();
        if !matches!(t, T::Eof) {
            self.i += 1;
        }
        t
    }
    pub fn nl(&mut self) {
        while matches!(self.peek(), T::Nl) {
            self.i += 1;
        }
    }
    pub fn kw(&self, k: &str) -> bool {
        matches!(self.peek(), T::Id(s) if s == k)
    }
    pub fn at_op(&self, o: &str) -> bool {
        matches!(self.peek(), T::Op(x) if *x == o)
    }
    pub fn at_p(&self, c: u8) -> bool {
        matches!(self.peek(), T::P(x) if *x == c)
    }
    pub fn p(&mut self, c: u8) -> Result<(), String> {
        if self.at_p(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(juv_rt::terr!("`{}` expected", "`{}` attendu", c as char))
        }
    }
    /// `;`/empty `Nl`s between statements.
    pub fn semi(&mut self) {
        loop {
            self.nl();
            if self.at_op(";") {
                self.i += 1;
            } else {
                return;
            }
        }
    }
    /// Mot/token fermant un bloc (`}` ; `else`/`in` restent
    /// visible — consumed by the parent).
    pub fn at_end(&self) -> bool {
        self.at_p(b'}') || matches!(self.peek(), T::Eof)
    }
}

pub fn file(src: &str) -> Result<Json, String> {
    let t = super::rrx::lex(src)?;
    let mut p = P { t, i: 0 };
    let mut body = vec![];
    loop {
        p.semi();
        if matches!(p.peek(), T::Eof) {
            break;
        }
        if p.at_p(b'}') {
            return Err(juv_rt::terr!("`}}` without opening block", "`}}` sans bloc ouvrant"));
        }
        body.extend(super::rrpb::stmt(&mut p).map_err(|e| {
            super::jsl::lerr(&p.t, p.i, e)
        })?);
    }
    Ok(super::jsj::obj("Module", &[("body", Json::Arr(body))]))
}
