//! `block`/`stmt`/`ident` du parseur Elixir — `do…end`,
//! stmts `Nl`/`;`, `def`/`defp`/`defmodule`/`if`/`case`/`for`/
//! `try`/`receive`, directives (`import`/`alias`/`use`) ignorées,
//! `@attr`→Assign `_at_x`, `raise`/`throw`.

use super::jsj::obj;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

/// Stmts until `at_end` (not consumed). `in_do` = inside a
/// `do…end` block (`end` required by the caller).
pub fn block(p: &mut P, _in_do: bool) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    loop {
        p.semi();
        if p.at_end() {
            return Ok(body);
        }
        body.extend(stmt(p)?);
    }
}

/// Corps `do…end` / `do: e` (forme courte keyword). Retourne
/// also collect any `else:`/`after:` clauses.
pub fn do_block(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if p.at_op("do") || p.kw("do") {
        p.i += 1;
        let b = block(p, true)?;
        p.nl();
        return Ok(b); // `end` consumed by the caller (else/etc.)
    }
    if p.at_op(",") {
        // `def f(), do: e` — keyword forme.
        p.i += 1;
        p.nl();
        if p.kw("do") && p.at_op(":") {
            p.i += 2;
            return stmt(p);
        }
    }
    if p.kw("do") && matches!(p.at(1), T::Op(o) if *o == ":") {
        p.i += 2; // `do: e` without `,`
        return stmt(p);
    }
    // Implicit end-of-line body: `def f(), do: e` already seen;
    // `if c, do: e` — else a stmt.
    Err(juv_rt::terr!("`do…end` or `do: e` expected", "`do…end` ou `do: e` attendu"))
}

/// Un statement → 0..n stmts Json.
pub fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    p.semi();
    type F = fn(&mut P) -> Result<Vec<Json>, String>;
    for (k, f) in [
        ("def", super::elps::def_ as F),
        ("defp", super::elps::def_),
        ("defmacro", super::elps::def_),
        ("defmodule", super::elps8::module_),
        ("defstruct", super::elps8::defstruct_),
        ("defprotocol", super::elps8::skip_block),
        ("defimpl", super::elps8::skip_block),
        ("defguard", super::elps8::skip_stmt),
        ("if", super::elps::if_stmt),
        ("unless", super::elps::unless_stmt),
        ("case", super::elps6::case_stmt),
        ("cond", super::elps6::cond_stmt),
        ("for", super::elps6::for_stmt),
        ("try", super::elps7::try_stmt),
        ("receive", super::elps6::receive_stmt),
        ("with", super::elps7::with_stmt),
        ("raise", super::elps8::raise_),
        ("throw", super::elps8::throw_),
        ("import", super::elps8::skip_stmt),
        ("alias", super::elps8::skip_stmt),
        ("use", super::elps8::skip_stmt),
        ("require", super::elps8::skip_stmt),
        ("quote", super::elps8::skip_block),
        ("defdelegate", super::elps8::skip_stmt),
        ("defoverridable", super::elps8::skip_stmt),
        ("defexception", super::elps8::skip_stmt),
        ("defcallback", super::elps8::skip_stmt),
        ("spec", super::elps8::skip_stmt),
        ("type", super::elps8::skip_stmt),
        ("typep", super::elps8::skip_stmt),
        ("behaviour", super::elps8::skip_stmt),
    ] {
        if p.kw(k) {
            p.i += 1;
            return f(p);
        }
    }
    if p.at_op("@") || p.kw("attr") {
        p.i += 1;
        let n = ident(p)?;
        let v = if p.at_end() {
            obj("Const", &[("v", Json::Bool(true))])
        } else {
            super::elpe::expr(p, 0)?
        };
        return Ok(vec![obj("Assign", &[("tg",
            juv_eval::json_parse::Json::Arr(vec![super::jsj::name(
                &format!("_at_{n}"))])), ("v", v)])]);
    }
    if p.at_end() {
        return Err(format!("`{:?}` inattendu", p.peek()));
    }
    super::elpe::stmt(p)
}

/// `Id` attendu (nom de fn/var/champ `.`/`map.key`).
pub fn ident(p: &mut P) -> Result<String, String> {
    match p.bump() {
        T::Id(s) => Ok(s),
        T::Str(s) => Ok(s),
        t => Err(juv_rt::terr!("ident expected, got {t:?}", "ident attendu, vu {t:?}")),
    }
}
