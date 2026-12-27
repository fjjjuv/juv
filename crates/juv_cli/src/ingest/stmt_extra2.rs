//! Bras `JImport`/`With`/`Match` de `stmt_extra::extra` —
//! statements rares de `juv ingest` (suite).

use super::pyexpr::{arr, expr, get, s, tag};
use super::stmt::{body, stmt};
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

const IND: &str = "    ";

/// `JImport{ m, k, as, names:[[src, dst]] }` → commentaire
/// (core Node) ou `import "m.juv" as a` + `dst = a.src`.
pub(super) fn jimport(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    let pad = IND.repeat(d);
    let (spec, a, k) = (s(j, "m"), s(j, "as"), s(j, "k"));
    if k == "core" {
        let mut dst0 = a;
        for nm in arr(j, "names") {
            if let Json::Arr(p) = nm {
                if let (Some(Json::Str(src)), Some(Json::Str(d))) =
                    (p.first(), p.get(1))
                {
                    if src == "default" {
                        dst0 = d;
                    } else {
                        return Err(juv_rt::terr!(
                            "named import `{src}` from Node core `{spec}` not supported (v0) — use `import * as ns`",
                            "import nommé `{src}` de `{spec}` (noyau Node) non supporté (v0) — `import * as ns` fonctionne",
                            src = src,
                            spec = spec
                        ));
                    }
                }
            }
        }
        out.push(format!("{pad}# import {dst0} from \"{spec}\" (noyau Node — appels mappés)"));
    } else {
        let m = super::jspi::local_path(spec);
        if a.is_empty() {
            out.push(format!("{pad}import \"{m}\""));
        } else {
            out.push(format!("{pad}import \"{m}\" as {a}"));
        }
        for nm in arr(j, "names") {
            if let Json::Arr(p) = nm {
                if let (Some(Json::Str(src)), Some(Json::Str(dst))) =
                    (p.first(), p.get(1))
                {
                    out.push(format!("{pad}{dst} = {a}.{src}"));
                }
            }
        }
    }
    Ok(())
}

/// `with a as b:` — chaque item émet sa ligne puis le body.
/// Seul `with open(...) as x:` est traduisible (`read_file` rend
/// le contenu — pas de protocole) ; autre gestionnaire Python →
/// refus (ses `__enter__`/`__exit__` ne sont pas les dunders juv).
pub(super) fn with_(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    let pad = IND.repeat(d);
    for it in arr(j, "items") {
        let Json::Arr(it) = it else { continue };
        let is_open = tag(&it[0]) == "Call"
            && get(&it[0], "f")
                .map(|f| s(f, "id") == "open")
                .unwrap_or(false);
        if !is_open {
            return Err(juv_rt::terr!(
                "ingest: `with` context manager not translatable (v0) — only `with open(p) as f:` is supported",
                "ingest : `with` non traduisible (v0) — seul `with open(p) as f:` est supporté"
            ));
        }
        out.push(match &it[1] {
            Json::Null => format!("{pad}with {}:", expr(&it[0])?),
            v => format!("{pad}with {} as {}:", expr(&it[0])?, expr(v)?),
        });
        let b = Json::Obj(BTreeMap::from([(
            "body".to_string(),
            get(j, "body").unwrap().clone(),
        )]));
        for st in arr(&b, "body") {
            stmt(st, d + 1, out)?;
        }
    }
    Ok(())
}

/// `match subj:` — les gardes de pattern-classe fusionnent
/// avec la garde du case (`and`, ordre préservé).
pub(super) fn match_(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    let pad = IND.repeat(d);
    out.push(format!("{pad}match {}:", expr(get(j, "subj").unwrap())?));
    for c in arr(j, "cs") {
        let Json::Arr(c) = c else { continue };
        let (p, xg) = super::pat::pat(&c[0])?;
        // A class pattern's guard merges with
        // the case's guard (`and` — order preserved:
        // checks du pattern d'abord).
        let g = match (&c[1], xg) {
            (Json::Null, None) => String::new(),
            (Json::Null, Some(x)) => format!(" if {x}"),
            (g, None) => format!(" if {}", expr(g)?),
            (g, Some(x)) => format!(" if ({x}) and ({})", expr(g)?),
        };
        out.push(format!("{pad}{IND}case {p}{g}:"));
        body(&super::stmt_extra::fake(&c[2]), d + 1, out)?;
    }
    Ok(())
}
