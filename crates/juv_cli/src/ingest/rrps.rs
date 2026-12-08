//! Statements de contrôle R (T3) : `if`/`else if`/`else`,
//! `while`, `for (v in e)`, `repeat {…}`→`while true`.
//! Corps `{…}` ou stmt unique (`rrpb::body`) ; `else` accepté
//! après un `}` même sur la ligne suivante.

use super::jsj::*;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// `if (c) a [else if c b] [else c]` → `If`/`ore` chaînés.
pub fn if_(p: &mut P) -> Result<Vec<Json>, String> {
    let c = cond(p)?;
    let (body, braced) = super::rrpb::body(p)?;
    let mut ore = vec![];
    // `else` : sur place (stmt unique) ou après newline si `}`.
    if braced {
        p.nl();
    }
    if p.kw("else") {
        p.i += 1;
        if p.kw("if") {
            p.i += 1;
            ore = if_(p)?; // `else if` → If niché dans `ore`
        } else {
            ore = super::rrpb::body(p)?.0;
        }
    }
    Ok(vec![obj("If", &[("test", c), ("body", Json::Arr(body)),
        ("ore", Json::Arr(ore))])])
}

/// `( c )` — condition entre parenthèses.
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

/// `for (v in e) corps` — R itère les valeurs (indices Julia
/// déjà gérés par `:` → `range` inclus).
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    p.p(b'(')?;
    p.nl();
    let v = match p.bump() {
        super::jsl::T::Id(s) => obj("Name", &[("id", js(&s))]),
        t => return Err(format!("variable `for` attendue, vu {t:?}")),
    };
    if !p.kw("in") {
        return Err("`for (v in e)` attendu".into());
    }
    p.i += 1;
    let it = super::rrpe::expr(p, 0)?;
    p.nl();
    p.p(b')')?;
    let (body, _) = super::rrpb::body(p)?;
    Ok(vec![obj("For", &[("tg", v), ("it", it),
        ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))])])
}

/// `repeat corps` → `while true` (sortie par `break`).
pub fn repeat_(p: &mut P) -> Result<Vec<Json>, String> {
    let (body, _) = super::rrpb::body(p)?;
    Ok(vec![obj("While", &[
        ("test", obj("Const", &[("v", Json::Bool(true))])),
        ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))])])
}
