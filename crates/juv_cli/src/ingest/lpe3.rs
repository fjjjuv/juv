//! Expressions Lua (suite de `lpe.rs`) : suffixes `.x` `[e]`
//! `(…)` `:m(…)` `"s"` `{…}` après un atome.

use super::jsj::{call, obj};
use super::jsl::T;
use super::lp::P;
use super::lpe::{expr, ncall};
use juv_eval::json_parse::Json;

/// Atom → then suffixes `.x` `[e]` `(…)` `:m(…)` `"s"` `{…}`.
pub(super) fn suffixed(p: &mut P) -> Result<Json, String> {
    p.nl();
    let mut v = super::lpe2::atom(p)?;
    loop {
        p.nl();
        if p.at_op(".") {
            p.i += 1;
            let T::Id(n) = p.bump() else {
                return Err(juv_rt::terr!("ident expected after `.`", "ident après `.` attendu"));
            };
            // `string.format`/`math.pi`… — tables de modules
            // Lua routées sur les builtins (B22).
            if super::pyexpr::tag(&v) == "Name" {
                if let Some(r) = super::lmod::member(
                    super::pyexpr::s(&v, "id"), &n) {
                    v = r;
                    continue;
                }
            }
            v = ncall("jget",
                vec![v, obj("Const", &[("v", Json::Str(n))])]);
        } else if p.at_p(b'[') {
            p.i += 1;
            let s = expr(p, 0)?;
            if !p.at_p(b']') {
                return Err(juv_rt::terr!("`]` expected", "`]` attendu"));
            }
            p.i += 1;
            v = ncall("lget", vec![v, s]);
        } else if p.at_op(":") {
            p.i += 1;
            let T::Id(m) = p.bump() else {
                return Err(juv_rt::terr!("method expected after `:`", "méthode après `:` attendue"));
            };
            let mut a = super::lpe2::call_args(p)?;
            a.insert(0, v.clone());
            v = call(ncall("jget",
                vec![v, obj("Const", &[("v", Json::Str(m))])]), a);
        } else if p.at_op("(") || matches!(p.peek(), T::Str(_) | T::P(b'{')) {
            v = call(v, super::lpe2::call_args(p)?);
        } else {
            return Ok(v);
        }
    }
}
