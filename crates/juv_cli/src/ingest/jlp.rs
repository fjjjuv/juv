//! Julia parser v0 (T3) → Python-AST Json. `end` closes
//! blocs (`function`/`if`/`while`/`for`/`let`/`begin`/`try`/
//! `struct`); `Nl`/`;` separate stmts. Exprs `jlpe`.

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
    pub fn op(&mut self, o: &str) -> Result<(), String> {
        if self.at_op(o) {
            self.i += 1;
            Ok(())
        } else {
            Err(juv_rt::terr!("`{o}` expected, got {:?}", "`{o}` attendu, vu {:?}", self.peek()))
        }
    }
    pub fn at_p(&self, p: u8) -> bool {
        matches!(self.peek(), T::P(c) if *c == p)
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
/// Block-closing keyword (`else`/`elseif`/`catch`/`finally`
    /// included — the parent `stmt` consumes them).
    pub fn at_end(&self) -> bool {
        ["end", "else", "elseif", "catch", "finally", "until"]
            .iter()
            .any(|k| self.kw(k))
            || matches!(self.peek(), T::Eof)
    }
}

pub fn file(src: &str) -> Result<Json, String> {
    let t = super::jlx::lex(src)?;
    let mut p = P { t, i: 0 };
    let mut body = vec![];
    loop {
        p.semi();
        if matches!(p.peek(), T::Eof) {
            break;
        }
        if p.at_end() {
            return Err(format!("{}: {}", super::jsl::line(&p.t, p.i),
                juv_rt::terr!("`{}` without opening block", "`{}` sans bloc ouvrant", super::jsl::disp(p.peek()))));
        }
        body.extend(super::jlpb::stmt(&mut p).map_err(|e| {
            super::jsl::lerr(&p.t, p.i, e)
        })?);
    }
    Ok(super::jsj::obj("Module", &[("body", Json::Arr(body))]))
}
