//! Parseur Elixir v0 (T3-BEAM) → Json AST-Python. `do…end`
//! (blocs), stmts `Nl`/`;`, `defmodule` déballé v0, `def`/
//! `defp`/`defmacro`→`Fn`, expressions `elpe`, items `elps`.

use super::jsl::T;
use juv_eval::json_parse::Json;

pub struct P {
    pub t: Vec<T>,
    pub i: usize,
    /// Noms de `defmodule` vus — `M.f` → `M_f` au besoin (v0).
    pub mods: Vec<String>,
}

impl P {
    pub fn peek(&self) -> &T {
        self.t.get(self.i).unwrap_or(&T::Eof)
    }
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
    pub fn op(&mut self, o: &str) -> Result<(), String> {
        if self.at_op(o) {
            self.i += 1;
            Ok(())
        } else {
            Err(juv_rt::terr!("`{o}` expected", "`{o}` attendu"))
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
    /// Fin d'un bloc `do…end` : `end`/`else`/`after`/`rescue`/
    /// `catch`/`->`/`}`/Eof (not consumed — the parent decides).
    pub fn at_end(&self) -> bool {
        self.at_p(b'}')
            || matches!(self.peek(), T::Eof | T::Op("->"))
            || ["end", "else", "after", "rescue", "catch"]
                .iter()
                .any(|k| self.kw(k))
    }
}

pub fn file(src: &str) -> Result<Json, String> {
    let t = super::elx::lex(src)?;
    let mut p = P { t, i: 0, mods: vec![] };
    let body = super::elpb::block(&mut p, false).map_err(|e| {
        super::jsl::lerr(&p.t, p.i, e)
    })?;
    if !matches!(p.peek(), T::Eof) {
        return Err(juv_rt::terr!("unparsed remainder: {}", "reste non parsé : {}", super::jsl::disp(p.peek())));
    }
    Ok(super::jsj::obj("Module", &[("body", Json::Arr(body))]))
}
