//! Lua statements → Python-AST Json (same shape as `jsp`):
//! `block` collects until a closing keyword (`end`,
//! `else`, `elseif`, `until`). Blocs `do`/`then` aplatis ;
//! dispatch here, exprs `lpe`, control `lps`.

use super::jsl::T;
use super::ll::lex;
use juv_eval::json_parse::Json;

pub struct P {
    pub t: Vec<T>,
    pub i: usize,
    /// `function` anonyme multi-instructions → `def _la{N}`
    /// hissée ici (B28 — drainée en tête de module dans `file`).
    pub defs: Vec<Json>,
    pub anon: usize,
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
    /// Skips `Nl`s (ignored everywhere — no ASI in Lua).
    pub fn nl(&mut self) {
        while matches!(self.peek(), T::Nl) {
            self.i += 1;
        }
    }
    /// Current keyword (`end`/`then`/… are `Id`s).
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
    /// `end`/`else`/`elseif`/`until`/eof → fin de bloc.
    pub fn at_end(&self) -> bool {
        ["end", "else", "elseif", "until"].iter().any(|k| self.kw(k))
            || matches!(self.peek(), T::Eof)
    }
}

pub fn file(src: &str) -> Result<Json, String> {
    let t = lex(src)?;
    let mut p = P { t, i: 0, defs: vec![], anon: 0 };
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
        body.extend(stmt(&mut p).map_err(|e| {
            super::jsl::lerr(&p.t, p.i, e)
        })?);
    }
    // Définitions hissées (`function` anonymes) en tête.
    p.defs.extend(body);
    Ok(super::jsj::obj("Module", &[("body", Json::Arr(p.defs))]))
}

/// Stmts until `end`/`else`/`elseif`/`until`/eof (not consumed).
pub(super) fn block(p: &mut P) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    loop {
        p.semi();
        if p.at_end() {
            return Ok(body);
        }
        body.extend(stmt(p)?);
    }
}

/// Un statement → 0..n stmts Json.
pub(super) fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    use super::jsj::obj;
    p.semi();
    if p.kw("local") {
        p.i += 1;
        return super::lps::local(p);
    }
    if p.kw("function") {
        p.i += 1;
        return super::lpf::func_stmt(p);
    }
    for (k, f) in [
        ("if", super::lps::if_ as fn(&mut P) -> Result<Json, String>),
        ("while", super::lps2::while_),
        ("for", super::lps2::for_),
        ("repeat", super::lps2::repeat_),
    ] {
        if p.kw(k) {
            return Ok(vec![f(p)?]);
        }
    }
    if p.kw("do") {
        p.i += 1;
        let b = block(p)?;
        if !p.kw("end") { return Err(juv_rt::terr!("`end` expected (do)", "`end` attendu (do)")); }
        p.i += 1;
        return Ok(b);
    }
    if p.kw("return") {
        p.i += 1;
        let v = if p.at_end() || p.at_op(";") {
            Json::Null
        } else {
            super::lpe::explist1(p)?
        };
        return Ok(vec![obj("Return", &[("v", v)])]);
    }
    if p.kw("break") {
        p.i += 1;
        return Ok(vec![obj("Break", &[])]);
    }
    if p.kw("goto") { return Err(juv_rt::terr!("goto not supported (v0)", "goto non supporté (v0)")); }
    super::lps3::assign_or_call(p)
}
