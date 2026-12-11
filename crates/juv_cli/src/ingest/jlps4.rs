//! `struct` Julia (T3) → `class` + `init` — extrait `jlps2`
//! (≤150).

use super::jlp::P;
use super::jlpb::ident;
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `struct S f::T g … end` → `class S` + `init(self, f, g)`
/// (corps : `self.f = f` — convention `rcd2`). `mutable` et
/// `S <: T` erased (v0 without types).
pub fn struct_(p: &mut P) -> Result<Vec<Json>, String> {
    let n = ident(p)?;
    if p.at_op("<:") || p.at_op("<") {
        let _ = super::jlps::skip_ty(p); // `S <: T` — supertype effacé
    }
    let mut fs = vec![];
    loop {
        p.semi();
        if p.kw("end") || matches!(p.peek(), T::Eof) {
            break;
        }
        if p.kw("function") {
            return Err(juv_rt::terr!("internal constructor not supported (v0)", "constructeur interne non supporté (v0)"));
        }
        let f = ident(p)?;
        if p.at_op("::") {
            p.i += 1;
            super::jlps::skip_ty(p);
        }
        // `f = default` in the field → the init's default.
        if p.at_op("=") {
            p.i += 1;
            let _ = super::jlpe::expr(p, 0)?; // défaut effacé (v0)
        }
        fs.push(f);
        if p.at_op(",") || p.at_op(";") {
            p.i += 1;
        }
    }
    p.i += 1; // `end`
    let body: Vec<Json> = fs
        .iter()
        .map(|f| assign(attr(name("self"), f), name(f)))
        .collect();
    let init = obj("Fn", &[
        ("name", js("init")),
        ("args", Json::Arr({
            let mut a = vec![js("self")];
            a.extend(fs.iter().map(|f| js(f)));
            a
        })),
        ("defs", Json::Arr(vec![])),
        ("star", Json::Null),
        ("kw", Json::Null),
        ("decs", Json::Arr(vec![])),
        ("body", Json::Arr(body)),
    ]);
    Ok(vec![obj("Class", &[("name", js(&n)),
        ("bases", Json::Arr(vec![])), ("body", Json::Arr(vec![init])),
        ("decs", Json::Arr(vec![]))])])
}
