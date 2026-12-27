//! Parseur Python maison (X1) — `file(src)` → `Json` au format
//! exact shape of `pyast.rs` (the downstream `stmt.rs`/`pyexpr.rs`
//! inchangé). Flux : `pytok::toks` → `pypstmt`/`pypexpr`/`pypat`.

use super::pytok::{toks, T};
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

/// État du parseur : tokens + position.
pub struct P {
    pub t: Vec<T>,
    pub i: usize,
}

/// fast `{"t":k0, ...}` — `o(&[("t","Module"),("body",a(..))])`.
pub fn o(kvs: &[(&str, Json)]) -> Json {
    Json::Obj(
        kvs.iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}

pub fn a(v: Vec<Json>) -> Json { Json::Arr(v) }
pub fn s(v: &str) -> Json { Json::Str(v.into()) }
pub fn n() -> Json { Json::Null }
/// `{"t":"Const","v":v}` — also consumes the current token.
pub fn constj(p: &mut P, v: Json) -> Result<Json, String> {
    p.i += 1;
    Ok(o(&[("t", s("Const")), ("v", v)]))
}

/// Source Python → arbre `Json` tagué `{"t":...}` (contrat pyast).
/// `\r\n`/`\r` → `\n` : fins de ligne universelles (CPython idem).
pub fn file(src: &str) -> Result<Json, String> {
    let t = toks(&src.replace("\r\n", "\n").replace('\r', "\n"))?;
    let mut p = P { t, i: 0 };
    let mut body = Vec::new();
    p.nls();
    while !p.at_eof() {
        body.push(super::pypstmt::stmt(&mut p).map_err(|e| {
            super::pytok::lerr(&p.t, p.i, e)
        })?);
        p.nls();
    }
    Ok(o(&[("t", s("Module")), ("body", a(body))]))
}

impl P {
    pub fn at(&self) -> &T {
        self.t.get(self.i).unwrap_or(&T::Eof)
    }
    pub fn at2(&self) -> &T {
        self.t.get(self.i + 1).unwrap_or(&T::Eof)
    }
    pub fn at_eof(&self) -> bool {
        matches!(self.at(), T::Eof | T::Ded)
    }
    pub fn err<X>(&self, m: &str) -> Result<X, String> {
        Err(format!("py : {m}"))
    }
    pub fn is_op(&self, op: &str) -> bool {
        matches!(self.at(), T::Op(o) if *o == op)
    }
    pub fn is_op2(&self, op: &str) -> bool {
        matches!(self.at2(), T::Op(o) if *o == op)
    }
    pub fn eat_op(&mut self, op: &str) -> bool {
        if self.is_op(op) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    pub fn need_op(&mut self, op: &str) -> Result<(), String> {
        if self.eat_op(op) {
            Ok(())
        } else {
            self.err(&juv_rt::terr!("`{op}` expected", "`{op}` attendu"))
        }
    }
/// `Id(k)` at the head (keyword or name).
    pub fn is_id(&self, k: &str) -> bool {
        matches!(self.at(), T::Id(w) if w == k)
    }
    pub fn is_id2(&self, k: &str) -> bool {
        matches!(self.at2(), T::Id(w) if w == k)
    }
    pub fn eat_id(&mut self, k: &str) -> bool {
        if self.is_id(k) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    /// Consomme un identifiant quelconque → son texte.
    pub fn ident(&mut self) -> Result<String, String> {
        match self.at() {
            T::Id(w) => {
                let w = w.clone();
                self.i += 1;
                Ok(w)
            }
            _ => self.err(&juv_rt::terr!("name expected", "nom attendu")),
        }
    }
    /// Skips `Nl`s (empty logical lines).
    pub fn nls(&mut self) {
        while self.at() == &T::Nl {
            self.i += 1;
        }
    }
    /// Fin de ligne : `Nl`, `;` seul, `Ded` ou `Eof`.
    pub fn at_eol(&self) -> bool {
        matches!(self.at(), T::Nl | T::Ded | T::Eof)
    }
    /// Block after `:` — either stmts on the same line, or Ind..Ded.
    pub fn block(&mut self) -> Result<Vec<Json>, String> {
        self.need_op(":")?;
        self.nls();
        let mut out = Vec::new();
        if self.at() == &T::Ind {
            self.i += 1;
            while !self.at_eof() {
                out.push(super::pypstmt::stmt(self)?);
                self.nls();
            }
            if self.at() == &T::Ded {
                self.i += 1;
            }
        } else {
            while !self.at_eol() {
                out.push(super::pypstmt::small(self)?);
                if !self.eat_op(";") {
                    break;
                }
            }
            self.i += usize::from(self.at() == &T::Nl);
        }
        Ok(out)
    }
    pub fn expr(&mut self) -> Result<Json, String> {
        super::pypexpr::expr(self)
    }
}
