//! `for`/`switch` du front C.
//! `for (i=a; i<b; i+=k)` canonique → `for i in range(a, b, k)`
//! (signe connu via `++`/`+=` vs `--`/`-=`) ; sinon `init; while
//! (cond) { body; step }`. `switch` → chaîne `If` (chaque `case`
//! doit finir par `break` — fallthrough refusé v0).

use super::cc::P;
use super::jsj::{name, obj};
use juv_eval::json_parse::Json;

/// `for (init; cond; step) s`.
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    p.p(b'(')?;
    let init = init_part(p)?;
    p.op(";")?;
    let cond = if p.at_op(";") { None } else { Some(super::cce::expr(p)?) };
    p.op(";")?;
    let step = step_part(p)?;
    p.p(b')')?;
    let mut b = super::ccs::body(p)?;
    // Forme canonique → `range`.
    if let Some(f) = super::ccsr::range_form(&init, &cond, &step)? {
        b = vec![obj("For", &[("tg", obj("List", &[("elts", Json::Arr(vec![name(&f.0)]))])),
            ("it", f.1), ("body", Json::Arr(b)), ("ore", Json::Arr(vec![]))])];
        return Ok(b);
    }
    let mut out = init;
    let mut inner = b;
    inner.extend(step);
    out.push(obj("While", &[("test", cond.unwrap_or_else(|| super::clx::jnc(1.0))),
        ("body", Json::Arr(inner)), ("ore", Json::Arr(vec![]))]));
    Ok(out)
}

/// Init du `for` : décl `int i = e` ou assign `i = e` (stmts).
fn init_part(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if p.at_op(";") {
        return Ok(vec![]);
    }
    if p.at_type() {
        return super::ccd::decl(p);
    }
    super::cce3::assign_stmt(p, false)
}

/// Pas du `for` : `i++`/`i--`/`i+=e`/`i-=e`/`i=e` jusqu'à `)`.
fn step_part(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if p.at_p(b')') {
        return Ok(vec![]);
    }
    super::cce3::assign_stmt(p, false)
}
