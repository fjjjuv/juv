//! `tailify` (implicit return Elixir : dernier `ExprStmt` →
//! `Return`, aussi en queue d'`if`/`while`/`for`/`try`) et
//! `destructure` (`{a,b}`/`[h|t]` = v) — extraits `elps4` (≤150).

use super::jsj::{name, obj};
use juv_eval::json_parse::Json;

/// Elixir = implicit return: last `ExprStmt` → `Return`
/// (inside tail `if`/`while`/`for`/`try` too).
pub fn tailify(body: &mut Vec<Json>) {
    use super::pyexpr::{arr, get, tag};
    let Some(last) = body.last().cloned() else { return };
    if tag(&last) == "ExprStmt" {
        let v = get(&last, "v").cloned().unwrap_or(Json::Null);
        *body.last_mut().unwrap() =
            obj("Return", &[("v", v)]);
        return;
    }
    let t = tag(&last);
    if t == "If" || t == "While" || t == "For" || t == "Try" {
        for f in ["body", "ore"] {
            let mut b = arr(&last, f).to_vec();
            tailify(&mut b);
            if let Json::Obj(m) = body.last_mut().unwrap() {
                m.insert(f.into(), Json::Arr(b));
            }
        }
    }
}

/// `{a,b}`/`[a,b]`/`[h|t]` = `v` → `_d = v` + binds (`Sub`).
pub fn destructure(t: &Json, v: Json) -> Result<Vec<Json>, String> {
    let mut out = vec![obj("Assign", &[("tg",
        Json::Arr(vec![name("_d")])), ("v", v)])];
    let (_, binds) = super::elps3::pat_parts_pub(&name("_d"), t);
    out.extend(binds);
    Ok(out)
}
