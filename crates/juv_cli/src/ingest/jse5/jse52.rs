//! Corps de flèche → `Lambda` — extrait de `jse5.rs` (règle
//! ≤150 lignes). Helper du parsing `=>` (voir `jse5::arrow`).

use super::super::jse::expr;
use super::super::jsj::{js, obj, P};
use juv_eval::json_parse::Json;

/// Arrow body → Lambda; `{ stmts }` (B27) → `def _fa{N}` hissée
/// en `p.defs` + référence nommée ; un seul `return e` → `Lambda`
/// direct (juv lambda = 1 expression).
pub(super) fn lambda(p: &mut P, args: Vec<String>, defs: &[Json],
    star: Option<String>) -> Result<Json, String> {
    if p.at_p(b'{') {
        p.anon += 1;
        let nm = format!("_fa{}", p.anon);
        let f = super::super::jsp2::fn_named(&nm, args.clone(),
            defs.to_vec(), star, p)?;
        // Repli en Lambda quand le corps est `return e` unique.
        if let Some(b) = super::super::pyexpr::get(&f, "body") {
            if let Json::Arr(bs) = b {
                if let [one] = bs.as_slice() {
                    if super::super::pyexpr::tag(one) == "Return" {
                        let v = super::super::pyexpr::get(one, "v").cloned()
                            .unwrap_or(Json::Null);
                        return Ok(obj("Lambda", &[("args", Json::Arr(
                            args.iter().map(|a| js(a)).collect())),
                            ("v", v)]));
                    }
                }
            }
        }
        p.defs.push(f);
        return Ok(super::super::jsj::name(&nm));
    }
    if !defs.is_empty() {
        return Err(juv_rt::terr!("defaults in lambda v0 — use 'let f ='", "défauts en lambda v0 — utiliser 'let f ='"));
    }
    let v = expr(p)?;
    Ok(obj(
        "Lambda",
        &[("args", Json::Arr(args.iter().map(|a| js(a)).collect())), ("v", v)],
    ))
}
