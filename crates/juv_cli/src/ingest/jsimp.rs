//! Gate `import` JS (B15) : les specifiers nus npm sans `spec.js`
//! voisin sont refusés explicitement (plus de `import "fs.juv"`
//! cassé) ; un `spec.js` local avertit de l'ingester d'abord.

use juv_eval::json_parse::Json;
use std::path::Path;

/// `Err` liste les packages npm sans équivalent ; `Ok` avertit pour
/// chaque `spec.js` voisin à ingester.
/// `strict` (--strict, F6) : les imports locaux aussi → erreur.
pub fn check_strict(path: &str, j: &Json, strict: bool) -> Result<(), String> {
    let mut found = Vec::new();
    walk(j, &mut found, strict);
    if found.is_empty() {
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
