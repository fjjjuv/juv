//! Patterns `case` de `juv ingest` : descripteurs Python → texte
//! of Juv patterns (extracted from `stmt_extra.rs`, ≤150 rule).

use super::pyexpr::{arr, expr, get, s, tag};
use juv_eval::json_parse::Json;

/// Tagged Python pattern → (Juv pattern, extra guard). The
/// extra sert `PC` : `case Point(x=0,y=y)` se désucre en capture
/// `_mcls` + `isinstance`/`==`/walrus conditions on its attributes
/// — the case guard is merged by the caller.
pub(super) fn pat(j: &Json) -> Result<(String, Option<String>), String> {
    // Sub-patterns: a guarded one can't nest (its `_mcls`
    // capture is only bound at case head).
    let sub = |js: &[Json]| -> Result<Vec<String>, String> {
        let mut v = Vec::new();
        for p in js {
            let (p, g) = pat(p)?;
            if g.is_some() {
                return Err(juv_rt::terr!("nested class pattern not supported (v0)", "pattern de classe imbriqué non supporté (v0)"));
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
        // `PC`: pattern replaced by the `_mcls` capture — the
        // real logic is the extra guard (second match).
        "PC" => "_mcls".to_string(),
        k => return Err(juv_rt::terr!("unsupported Python pattern: {k}", "pattern Python non supporté : {k}")),
    }, match tag(j) {
        "PC" => {
            if !arr(j, "ps").is_empty() {
                return Err(juv_rt::terr!("positional MatchClass not supported (v0: kwd only)", "MatchClass positionnel non supporté (v0 : kwd seuls)"));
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
                        // direct `__walrus` (Juv doesn't read `:=`).
                        n => format!("__walrus(\"{n}\", {t})"),
                    },
                    k => return Err(juv_rt::terr!("unsupported kwd pattern: {k}", "pattern kwd non supporté : {k}")),
                });
            }
            return Ok(("_mcls".to_string(), Some(cond.join(" and "))));
        }
        _ => None,
    }))
}
