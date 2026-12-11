//! R control statements (T3): `if`/`else if`/`else`,
//! `while`, `for (v in e)`, `repeat {…}`→`while true`.
//! Corps `{…}` ou stmt unique (`rrpb::body`) ; `else` accepté
//! after a `}` even on the next line.

use super::jsj::*;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// `if (c) a [else if c b] [else c]` → chained `If`/`ore`.
pub fn if_(p: &mut P) -> Result<Vec<Json>, String> {
    let c = cond(p)?;
    let (body, braced) = super::rrpb::body(p)?;
    let mut ore = vec![];
    // `else`: in place (single stmt) or after newline if `}`.
    if braced {
        p.nl();
    }
    if p.kw("else") {
        p.i += 1;
        if p.kw("if") {
            p.i += 1;
            ore = if_(p)?; // `else if` → If nested in `ore`
        } else {
            ore = super::rrpb::body(p)?.0;
        }
    }
    Ok(vec![obj("If", &[("test", c), ("body", Json::Arr(body)),
        ("ore", Json::Arr(ore))])])
}

/// `( c )` — parenthesized condition.
fn cond(p: &mut P) -> Result<Json, String> {
    p.p(b'(')?;
    p.nl();
    let c = super::rrpe::expr(p, 0)?;
    p.nl();
    p.p(b')')?;
    Ok(c)
}

/// `while (c) corps`.
pub fn while_(p: &mut P) -> Result<Vec<Json>, String> {
    let c = cond(p)?;
    let (body, _) = super::rrpb::body(p)?;
    Ok(vec![obj("While", &[("test", c), ("body", Json::Arr(body)),
        ("ore", Json::Arr(vec![]))])])
}

/// `for (v in e) body` — R iterates values (Julia indices
/// already handled by `:` → inclusive `range`).
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    p.p(b'(')?;
    p.nl();
    let v = match p.bump() {
        super::jsl::T::Id(s) => obj("Name", &[("id", js(&s))]),
        t => return Err(juv_rt::terr!("`for` variable expected, got {t:?}", "variable `for` attendue, vu {t:?}")),
    };
    if !p.kw("in") {
        return Err(juv_rt::terr!("`for (v in e)` expected", "`for (v in e)` attendu"));
    }
    p.i += 1;
    let it = super::rrpe::expr(p, 0)?;
    p.nl();
    p.p(b')')?;
    let (body, _) = super::rrpb::body(p)?;
    Ok(vec![obj("For", &[("tg", v), ("it", it),
        ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))])])
}

/// `repeat body` → `while true` (exit via `break`).
pub fn repeat_(p: &mut P) -> Result<Vec<Json>, String> {
    let (body, _) = super::rrpb::body(p)?;
    Ok(vec![obj("While", &[
        ("test", obj("Const", &[("v", Json::Bool(true))])),
        ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))])])
}
