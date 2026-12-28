//! Python `import` gate (B4/B14) : modules with a dotted-call
//! mapping in `pyexpr` (`os`/`math`/`json`/`sys`) pass ; a sibling
//! `m.py` maps to `import "m.juv"` ; everything else refuses the
//! ingest with the explicit list rather than emitting broken juv.

use juv_eval::json_parse::Json;
use std::path::Path;

/// First segment has a call/attr rewrite table in `pyexpr`.
pub(super) fn mapped(m: &str) -> bool {
    let first = m.split('.').next().unwrap_or(m);
    ["os", "math", "json", "sys"].contains(&first)
}

/// Modules Python usuels : `os.sep`-style attr ou `os.getcwd()`-style
/// call non mappé → refus ingest (jamais `nom inconnu` au run).
pub fn known_mod(v: &str) -> bool {
    let first = v.split('.').next().unwrap_or(v);
    [
        "os", "sys", "math", "json", "re", "time", "random",
        "datetime", "collections", "itertools", "functools",
        "threading", "subprocess", "pathlib", "typing", "copy",
        "enum", "io", "abc", "pprint", "dataclasses",
    ]
    .contains(&first)
}

/// Recursively collects `("t":"Import")` → `(module, from?)`.
fn walk(j: &Json, out: &mut Vec<(String, bool)>) {
    match j {
        Json::Obj(m) => {
            if matches!(m.get("t"), Some(Json::Str(t)) if t == "Import") {
                let from = matches!(m.get("from"), Some(Json::Bool(true)));
                if let Some(Json::Arr(ms)) = m.get("mods") {
                    for md in ms {
                        if let Json::Str(x) = md {
                            if !x.is_empty() {
                                out.push((x.clone(), from));
                            }
                        }
                    }
                }
            }
            for v in m.values() {
                walk(v, out);
            }
        }
        Json::Arr(vs) => vs.iter().for_each(|v| walk(v, out)),
        _ => {}
    }
}

/// `Ok(local)` = sibling modules to emit as `import "m.juv"`.
/// `Err` lists every unmappable import — no `.juv` is written.
pub fn check(path: &str, j: &Json) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    walk(j, &mut found);
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let dir = Path::new(path)
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut local: Vec<String> = Vec::new();
    let mut bad: Vec<String> = Vec::new();
    for (m, from) in found {
        if mapped(&m) {
            continue;
        }
        let first = m.split('.').next().unwrap_or(&m);
        if dir.join(format!("{first}.py")).is_file() {
            // `import m` ET `from m import x` → module frère ;
            // les noms sont liés à l'émission (`x = m.x`).
            if !local.iter().any(|x| x == first) {
                local.push(first.to_string());
            }
        } else if from {
            bad.push(format!("from {m} import …"));
        } else {
            bad.push(m);
        }
    }
    if !bad.is_empty() {
        bad.sort();
        bad.dedup();
        return Err(juv_rt::terr!(
            "unsupported Python import(s): {list} — no juv equivalent (v0)",
            "import(s) Python non supporté(s) : {list} — pas d'équivalent juv (v0)",
            list = bad.join(", ")
        ));
    }
    Ok(local)
}
