//! Helpers extraits de `elpe4.rs` (règle ≤150 lignes) :
//! `max_cap` (captures `&N` Elixir) et `name_of` (nom du callee).

use juv_eval::json_parse::Json;

/// Plus grand `&N` (`Name(_aN)`) dans `e` — 0 sinon (capture `&`).
pub(crate) fn max_cap(j: &Json) -> usize {
    let self_n = match j {
        Json::Obj(o)
            if matches!(o.get("t"), Some(Json::Str(t)) if t == "Name") =>
        {
            o.get("id")
                .and_then(|i| match i {
                    Json::Str(s) => s
                        .strip_prefix("_a")
                        .and_then(|d| d.parse::<usize>().ok()),
                    _ => None,
                })
                .unwrap_or(0)
        }
        _ => 0,
    };
    let kids = match j {
        Json::Obj(o) => o.values().map(max_cap).max().unwrap_or(0),
        Json::Arr(a) => a.iter().map(max_cap).max().unwrap_or(0),
        _ => 0,
    };
    self_n.max(kids)
}

/// Call name: direct `Name` (`M.f` already fused into atom).
pub(crate) fn name_of(e: &Json) -> String {
    use super::super::pyexpr::{s, tag};
    if tag(e) == "Name" {
        return s(e, "id").to_string();
    }
    "_call".into()
}
