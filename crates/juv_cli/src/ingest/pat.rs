//! Patterns `case` de `juv ingest` : descripteurs Python → texte
//! de pattern Juv (extraits de `stmt_extra.rs`, règle ≤150).

use super::pyexpr::{arr, expr, get, s, tag};
use juv_eval::json_parse::Json;

/// Pattern Python tagué → (pattern Juv, garde extra). La garde
/// extra sert `PC` : `case Point(x=0,y=y)` se désucre en capture
/// `_mcls` + conditions `isinstance`/`==`/walrus sur ses attributs
/// — la garde de case est fusionnée par l'appelant.
pub(super) fn pat(j: &Json) -> Result<(String, Option<String>), String> {
    // Sous-patterns : un gardé ne peut pas s'imbriquer (sa capture
    // `_mcls` n'est liée qu'en tête de case).
    let sub = |js: &[Json]| -> Result<Vec<String>, String> {
        let mut v = Vec::new();
        for p in js {
            let (p, g) = pat(p)?;
            if g.is_some() {
                return Err("pattern de classe imbriqué non supporté (v0)".into());
            }
            v.push(p);
        }
        Ok(v)
    };
    Ok((match tag(j) {
        "PV" => expr(get(j, "e").unwrap())?,
        "PA" => s(j, "n").to_string(),
        "PS" => format!("[{}]", sub(arr(j, "ps"))?.join(", ")),
        "PO" => sub(arr(j, "ps"))?.join(", "),
        // `[a, *rest]` (MatchStar) / `{"k": p}` (MatchMapping)
        "PStar" => format!("*{}", s(j, "n")),
        "PM" => {
            let mut ps = Vec::new();
            for (i, v) in arr(j, "ps").iter().enumerate() {
                ps.push(format!("{}: {}", expr(&arr(j, "ks")[i])?, sub(&[v.clone()])?[0]));
            }
            format!("{{{}}}", ps.join(", "))
        }
        // `PC` : pattern remplacé par la capture `_mcls` — la
        // vraie logique est la garde extra (second match).
        "PC" => "_mcls".to_string(),
        k => return Err(format!("pattern Python non supporté : {k}")),
    }, match tag(j) {
        "PC" => {
            if !arr(j, "ps").is_empty() {
                return Err("MatchClass positionnel non supporté (v0 : kwd seuls)".into());
            }
            let cls = expr(get(j, "c").unwrap())?;
            let mut cond = vec![format!("isinstance(_mcls, {cls})")];
            for (i, kp) in arr(j, "kp").iter().enumerate() {
                let attr = arr(j, "ka").get(i).and_then(|a| {
                    if let Json::Str(s) = a { Some(s.as_str()) } else { None }
                }).unwrap_or("");
                let t = format!("_mcls.{attr}");
                cond.push(match tag(kp) {
                    "PV" => format!("{t} == {}", expr(get(kp, "e").unwrap())?),
                    "PA" => match s(kp, "n") {
                        "_" => continue,
                        // `__walrus` direct (Juv ne lit pas `:=`).
                        n => format!("__walrus(\"{n}\", {t})"),
                    },
                    k => return Err(format!("pattern kwd non supporté : {k}")),
                });
            }
            return Ok(("_mcls".to_string(), Some(cond.join(" and "))));
        }
        _ => None,
    }))
}
