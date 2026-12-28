//! Méthodes str Python `o.f(args)` (N45) — le sucre juv
//! `f(o, args)` inverse l'ordre pour `.join` et ne connaît pas
//! `.format` : interception avant l'émission générique.

use super::pyexpr::{expr, get, s, tag};
use juv_eval::json_parse::Json;

/// `Call{f:Attr}` → émission juv si méthode gérée, `None` sinon.
pub(super) fn str_method(fj: &Json, ps: &[String]) -> Result<Option<String>, String> {
    match s(fj, "a") {
        // `sep.join(l)` → `join(l, sep)` (ordre corrigé).
        "join" if ps.len() == 1 => Ok(Some(format!(
            "join({}, {})",
            ps[0],
            expr(get(fj, "v").unwrap())?
        ))),
        // `"{…}".format(a, …)` → `rformat("{…}", a, …)` — juv
        // partage la syntaxe `{}`/`{N}`/`{:spec}` ; `{name}`/
        // `{o.attr}`/`{!r}` → refus nommé.
        "format" => {
            let v = get(fj, "v").unwrap();
            let t = if tag(v) == "Const" { get(v, "v") } else { None };
            let Some(Json::Str(t)) = t else {
                return Err(juv_rt::terr!(
                    "ingest: `.format` on a non-literal template unsupported (v0)",
                    "ingest : `.format` sur gabarit non littéral non supporté (v0)"));
            };
            tpl_check(t)?;
            let q = t
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n");
            let mut args = vec![format!("\"{q}\"")];
            args.extend(ps.iter().cloned());
            Ok(Some(format!("rformat({})", args.join(", "))))
        }
        _ => Ok(None),
    }
}

/// Valide le gabarit : `{{`/`}}` littéraux ; chaque `{champ[:spec]}`
/// exige un champ vide (`{}` séquentiel) ou numérique (`{0}`).
fn tpl_check(t: &str) -> Result<(), String> {
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c == '{' && it.peek() == Some(&'{') {
            it.next();
        } else if c == '{' {
            let field: String = it
                .by_ref()
                .take_while(|x| *x != ':' && *x != '}')
                .collect();
            if !field.chars().all(|c| c.is_ascii_digit()) {
                return Err(juv_rt::terr!(
                    "ingest: `.format` field `{{{field}…}}` unsupported (v0) — `{{}}`/`{{N}}`/`{{:spec}}` only",
                    "ingest : champ `.format` `{{{field}…}}` non supporté (v0) — `{{}}`/`{{N}}`/`{{:spec}}` seuls"));
            }
        } else if c == '}' && it.peek() == Some(&'}') {
            it.next();
        }
    }
    Ok(())
}
