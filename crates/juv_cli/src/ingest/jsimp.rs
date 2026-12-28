//! Gate `import` JS (B15) : les specifiers nus npm sans `spec.js`
//! voisin sont refusés explicitement (plus de `import "fs.juv"`
//! cassé) ; un `spec.js` local avertit de l'ingester d'abord.

use juv_eval::json_parse::Json;
use std::path::Path;

/// `Err` liste les packages npm sans équivalent ; `Ok` avertit pour
/// chaque `spec.js` voisin à ingester.
/// `strict` (--strict, F6) : les imports locaux aussi → erreur.
/// Refuse aussi toute référence async/DOM non traduisible
/// (`Promise`, `setTimeout`, `.then`…) — juv est synchrone :
/// jamais de `nom inconnu` au run.
pub fn check_strict(path: &str, j: &Json, strict: bool) -> Result<(), String> {
    let mut asyncs = Vec::new();
    walk_async(j, &mut asyncs);
    if !asyncs.is_empty() {
        asyncs.sort();
        asyncs.dedup();
        return Err(juv_rt::terr!(
            "unsupported JS async/DOM reference(s): {list} — juv is synchronous (v0)",
            "référence(s) async/DOM JS non supportée(s) : {list} — juv est synchrone (v0)",
            list = asyncs.join(", ")
        ));
    }
    let mut found = Vec::new();
    walk(j, &mut found, strict);
    // N53 : `require('m')` npm/local — refus direct (l'émission
    // est `jrequire_err` = échec garanti au run, sibling compris).
    let mut req = Vec::new();
    super::ingchk::require_specs(j, &mut req);
    if found.is_empty() && req.is_empty() {
        return Ok(());
    }
    let dir = Path::new(path)
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut bad = Vec::new();
    for spec in found {
        let first = spec.split('/').next().unwrap_or(&spec);
        if dir.join(format!("{first}.js")).is_file() && !strict {
            eprintln!(
                "{}",
                juv_rt::terr!(
                    "ingest: local module `{first}` — run `juv ingest {first}.js` first",
                    "ingest : module local `{first}` — lancez `juv ingest {first}.js` d'abord",
                    first = first
                )
            );
        } else {
            bad.push(spec);
        }
    }
    bad.extend(req);
    if !bad.is_empty() {
        bad.sort();
        bad.dedup();
        return Err(juv_rt::terr!(
            "unsupported JS import(s): {list} — npm package or strict-mode local import (v0)",
            "import(s) JS non supporté(s) : {list} — package npm ou import local en mode --strict (v0)",
            list = bad.join(", ")
        ));
    }
    Ok(())
}

/// Collecte les références injouables en juv synchrone :
/// `Name` async/DOM (`Promise`, timers, sockets…) et appels
/// `.then`/`.catch`/`.finally` (chaînes Promise) + `fetch` à options.
fn walk_async(j: &Json, out: &mut Vec<String>) {
    const ASYNC: &[&str] = &[
        "Promise", "setTimeout", "setInterval", "clearTimeout",
        "clearInterval", "queueMicrotask", "requestAnimationFrame",
        "XMLHttpRequest", "WebSocket", "EventSource", "Worker",
        "localStorage", "sessionStorage",
    ];
    fn s(v: Option<&Json>) -> Option<&str> {
        match v {
            Some(Json::Str(x)) => Some(x.as_str()),
            _ => None,
        }
    }
    if let Json::Obj(m) = j {
        match s(m.get("t")) {
            Some("Name") => {
                if let Some(id) = s(m.get("id")) {
                    if ASYNC.contains(&id) {
                        out.push(id.to_string());
                    }
                }
            }
            Some("Call") => {
                if let Some(Json::Obj(f)) = m.get("f") {
                    if s(f.get("t")) == Some("Attr") {
                        // `.json()` = API fetch (N37) — refusée aussi.
                        if let Some(a @ ("then" | "catch" | "finally" | "json")) =
                            s(f.get("a"))
                        {
                            out.push(format!(".{a}(…)"));
                        }
                    }
                    if s(f.get("t")) == Some("Name")
                        && s(f.get("id")) == Some("fetch")
                        && matches!(m.get("a"),
                            Some(Json::Arr(a)) if a.len() > 1)
                    {
                        out.push("fetch(…, options)".to_string());
                    }
                }
            }
            _ => {}
        }
        for v in m.values() {
            walk_async(v, out);
        }
    } else if let Json::Arr(vs) = j {
        vs.iter().for_each(|v| walk_async(v, out));
    }
}

/// `JImport` npm → specifier brut ; `strict` : `local` aussi.
fn walk(j: &Json, out: &mut Vec<String>, strict: bool) {
    match j {
        Json::Obj(m) => {
            let is_imp = matches!(m.get("t"), Some(Json::Str(t)) if t == "JImport")
                && matches!(m.get("k"), Some(Json::Str(k))
                    if k == "npm" || (strict && k == "local"));
            if is_imp {
                if let Some(Json::Str(s)) = m.get("m") {
                    out.push(s.clone());
                }
            }
            for v in m.values() {
                walk(v, out, strict);
            }
        }
        Json::Arr(vs) => vs.iter().for_each(|v| walk(v, out, strict)),
        _ => {}
    }
}
