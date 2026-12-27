//! Rust front v0 → Python-AST Json: safe subset.
//! Shared `P`; `file` pre-scans `impl T {…}` (spans) to
//! merge them into the `class T` emitted at the `struct` decl.
//! Rules: `struct`→`class` (field init `=none`), `p.x`→`attr`,
//! `println!`/`format!`→`rprintln`/`rformat`, `vec![]`→List,
//! `match`→If/IfExp, `for x in a..b`→`range`, `.m()`→table `rmet`.
//! `main` defined → `main()` call emitted at file end.

use super::jsl::T;
use super::rlx::lex;
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

pub struct P {
    pub t: Vec<T>,
    pub i: usize,
    /// `struct Nom` → champs déclarés (ordre = init positionnel).
    pub structs: BTreeMap<String, Vec<String>>,
    /// `impl Name` → method names (pre-scan): `p.m()` where `p`
    /// is struct-typed → native `p.m()` call (not the table).
    pub smeths: BTreeMap<String, std::collections::BTreeSet<String>>,
    /// Variable → nom de struct (`let p = P::new(…)` / `N{…}`).
    pub tys: BTreeMap<String, String>,
    /// Spans de corps `impl Nom {…}` → (début `{`, fin `}`), et
    /// those already emitted in a `class` (avoids double emission).
    pub impls: BTreeMap<String, Vec<(usize, usize)>>,
    /// Current impl type stack — `Self` → this name.
    pub imps: Vec<String>,
    /// `enum N` déclarés → `N::V` → nom `N_V`.
    pub enums: std::collections::BTreeSet<String>,
    /// `main` encountered → call emitted at the end.
    pub has_main: bool,
    /// Compteur de temporaries (`_d0`, `_m`, …).
    pub tmp: usize,
    /// >0 = contexte de condition (`if`/`while`/`for`/`match`) —
    /// `Ident{` is NOT a struct literal.
    pub nosl: u32,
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
    /// current `o` → consumed + `nl`, else error.
    pub fn op(&mut self, o: &str) -> Result<(), String> {
        if !self.at_op(o) {
            return Err(juv_rt::terr!("`{o}` expected, got {:?}", "`{o}` attendu, vu {:?}", self.peek()));
        }
        self.i += 1;
        self.nl();
        Ok(())
    }
    pub fn at_p(&self, c: u8) -> bool {
        matches!(self.peek(), T::P(x) if *x == c)
    }
    pub fn p(&mut self, c: u8) -> Result<(), String> {
        if !self.at_p(c) {
            return Err(juv_rt::terr!("`{}` expected, got {:?}", "`{}` attendu, vu {:?}", c as char, self.peek()));
        }
        self.i += 1;
        self.nl();
        Ok(())
    }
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
    /// Nom de temporary unique (`_d0`, `_d1`, …).
    pub fn fresh(&mut self) -> String {
        let n = self.tmp;
        self.tmp += 1;
        format!("_d{n}")
    }
    /// `#[…]`/`#![…]` sautés.
    pub fn attrs(&mut self) {
        super::rch::attrs(self);
    }
    /// Skips a balanced block from the current `open`.
    pub fn skip_bal(&mut self, open: u8) -> Result<usize, String> {
        super::rch::skip_bal(self, open)
    }
    /// Current token = lifetime `'a` / label marker.
    pub fn at_lt(&self) -> bool {
        matches!(self.peek(), T::Id(s) if s.starts_with('\''))
    }
}

/// `<f.rs>` → Module. `impl` pré-scannés → fusion `class`.
pub fn file(src: &str) -> Result<Json, String> {
    let t = lex(src)?;
    let (impls, smeths) = super::rcd4::scan_impls(&t);
    let mut p = P {
        t,
        i: 0,
        structs: BTreeMap::new(),
        smeths,
        tys: BTreeMap::new(),
        impls,
        imps: vec![],
        enums: std::collections::BTreeSet::new(),
        has_main: false,
        tmp: 0,
        nosl: 0,
    };
    let mut body = vec![];
    while !matches!(p.peek(), T::Eof) {
        p.semi();
        p.attrs();
        if matches!(p.peek(), T::Eof) {
            break;
        }
        body.extend(super::rcs::stmt(&mut p).map_err(|e| {
            super::jsl::lerr(&p.t, p.i, e)
        })?);
    }
    if p.has_main {
        body.push(super::jsj::obj("ExprStmt", &[(
            "v",
            super::jsj::call(super::jsj::name("main"), vec![]),
        )]));
    }
    Ok(super::jsj::obj("Module", &[("body", Json::Arr(body))]))
}
