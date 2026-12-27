//! C front v0 → Python-AST Json: procedural subset.
//! Shared `P`; stmt dispatch here; exprs `cce`, control
//! `ccs`, declarations/functions `ccd`. Rules: `.`/`->` →
//! `jget` (structs = dicts), `a[i]` → `Index` (native 0-base),
//! `printf`→`cprintf`, `puts`→`print`. `main` defined → call
//! `main()` émis en fin de fichier.

use super::clx::lex;
use super::jsl::T;
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

pub struct P {
    pub t: Vec<T>,
    pub i: usize,
    /// `struct Nom { f1, f2 }` → champs (init `{…}` ordonné).
    pub structs: BTreeMap<String, Vec<String>>,
    /// `main` encountered → call emitted at the end.
    pub has_main: bool,
}

impl P {
    pub fn peek(&self) -> &T {
        self.t.get(self.i).unwrap_or(&T::Eof)
    }
    pub fn at(&self, n: usize) -> &T {
        self.t.get(self.i + n).unwrap_or(&T::Eof)
    }
    pub fn bump(&mut self) -> T {
        let t = self.peek().clone();
        if !matches!(t, T::Eof) {
            self.i += 1;
        }
        t
    }
    /// `Nl`s not significant in C (`;` structures everything).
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
            self.nl();
            Ok(())
        } else {
            Err(juv_rt::terr!("`{o}` expected, got {:?}", "`{o}` attendu, vu {:?}", self.peek()))
        }
    }
    pub fn at_p(&self, c: u8) -> bool {
        matches!(self.peek(), T::P(x) if *x == c)
    }
    pub fn p(&mut self, c: u8) -> Result<(), String> {
        if self.at_p(c) {
            self.i += 1;
            self.nl();
            Ok(())
        } else {
            Err(juv_rt::terr!("`{}` expected, got {:?}", "`{}` attendu, vu {:?}", c as char, self.peek()))
        }
    }
    /// `;` + empty `Nl`s between statements.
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
    /// Current token opens a declaration (known type word).
    pub fn at_type(&self) -> bool {
        const TY: &[&str] = &[
            "void", "char", "short", "int", "long", "float", "double",
            "bool", "_Bool", "signed", "unsigned", "const", "static",
            "volatile", "register", "extern", "auto", "inline",
            "struct", "enum", "union", "size_t",
        ];
        matches!(self.peek(), T::Id(s) if TY.contains(&s.as_str()))
    }
}

/// `<f.c>` → Module. `#define N x` already substituted by `clx`.
pub fn file(src: &str) -> Result<Json, String> {
    let t = lex(src)?;
    let mut p =
        P { t, i: 0, structs: BTreeMap::new(), has_main: false };
    let mut body = vec![];
    while !matches!(p.peek(), T::Eof) {
        p.semi();
        if matches!(p.peek(), T::Eof) {
            break;
        }
        body.extend(super::ccs::stmt(&mut p).map_err(|e| {
            super::jsl::lerr(&p.t, p.i, e)
        })?);
    }
    if p.has_main {
        body.push(super::jsj::obj("ExprStmt", &[("v",
            super::jsj::call(super::jsj::name("main"), vec![]))]));
    }
    Ok(super::jsj::obj("Module", &[("body", Json::Arr(body))]))
}
