//! Python-AST Json constructors emitted by the JS parser
//! (`jsp`/`jse`) — the shape follows `pyast.rs`: `{"t":…, fields…}`.

use super::jsl::T;
use juv_eval::json_parse::Json;

/// `{"t":t, fields…}` — fields are ordered (BTreeMap).
pub fn obj(t: &str, fs: &[(&str, Json)]) -> Json {
    let mut m = std::collections::BTreeMap::new();
    m.insert("t".into(), Json::Str(t.into()));
    for (k, v) in fs {
        m.insert(k.to_string(), v.clone());
    }
    Json::Obj(m)
}

pub fn js(x: &str) -> Json { Json::Str(x.into()) }
pub fn jn(x: f64) -> Json { Json::Num(x) }
pub fn name(id: &str) -> Json { obj("Name", &[("id", js(id))]) }
/// `v.a` — Attr{ v, a }.
pub fn attr(v: Json, a: &str) -> Json {
    obj("Attr", &[("v", v), ("a", js(a))])
}
pub fn call(f: Json, a: Vec<Json>) -> Json {
    obj("Call", &[("f", f), ("a", Json::Arr(a)), ("k", Json::Arr(vec![]))])
}
/// `x op r` — comparison to one operand.
pub fn cmp(l: Json, op: &str, r: Json) -> Json {
    obj("Compare", &[("l", l), ("ops", Json::Arr(vec![js(op)])),
                    ("cs", Json::Arr(vec![r]))])
}
pub fn bin(l: Json, op: &str, r: Json) -> Json {
    obj("BinOp", &[("op", js(op)), ("l", l), ("r", r)])
}
/// `tg = v` (Assign) / `tg op= v` (Aug — `op` without the `=`).
pub fn assign(tg: Json, v: Json) -> Json {
    obj("Assign", &[("tg", Json::Arr(vec![tg])), ("v", v)])
}
pub fn aug(tg: Json, op: &str, v: Json) -> Json {
    obj("Aug", &[("tg", tg), ("op", js(op)), ("v", v)])
}
/// `jadd(l, r)` — JS `+` (concat if str/list, coerce none/bool).
pub fn jadd2(l: Json, r: Json) -> Json {
    call(name("jadd"), vec![l, r])
}
/// Compteur de profondeur d'imbrication `([{` → `Nl` visible seulement
/// en surface (ASI simplifié). `saw_nl` : un `nl()` en surface a
/// crossed a line end → `boundary` accepts it even if the `Nl`
/// was eaten by a continuation (`let a=1,\n b=2`). `oc`:
/// counter of optional-chaining temporaries `_ocN`.
#[derive(Clone)]
pub struct P {
    pub t: Vec<T>,
    pub i: usize,
    pub dp: usize,
    pub saw_nl: bool,
    pub oc: usize,
    /// Namespaces `import * as M` — `M.k` émet `Attr` (module),
    /// not `Sub` (dict).
    pub im: Vec<String>,
    /// Names of declared `function*`s — `f()` → `jgen(f())`
    /// (iterator `{_it, _i}` for `.next()`).
    pub gens: Vec<String>,
    /// Dossier du fichier source — résolution `export * from`
    /// (re-reads the target module to list its exports).
    pub dir: std::path::PathBuf,
    /// Exported names of the current module (`export …` pushes them) —
    /// read by the parent module for by-name `export *`.
    pub exports: Vec<String>,
    /// Profondeur de résolution `export *` (anti-cycle, borne 8).
    pub depth: u8,
    /// Warning `async/await effacé` déjà émis (une fois, B16).
    pub wasync: bool,
    /// Flèches à bloc hissettent des `def _fa{N}` ici (B27) —
    /// drainées en tête de module par `jsp::file`.
    pub defs: Vec<Json>,
    pub anon: usize,
}

impl P {
    pub fn peek(&self) -> &T {
        &self.t[self.i]
    }
    /// Looks `n` tokens ahead (skipping `Nl`s).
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
        let x = self.t[self.i].clone();
        self.i += 1;
        x
    }
    /// Skips all `Nl`s (called when the grammar allows) —
    /// remembers passing outside `([{` for `boundary`.
    pub fn nl(&mut self) {
        let mut seen = false;
        while matches!(self.peek(), T::Nl) {
            self.i += 1;
            seen = true;
        }
        if seen && self.dp == 0 {
            self.saw_nl = true;
        }
    }
    pub fn kw(&self, s: &str) -> bool {
        matches!(self.peek(), T::Id(x) if x == s)
    }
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
