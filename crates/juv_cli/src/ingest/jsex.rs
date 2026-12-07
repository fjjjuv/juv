//! `export *` — résolution par nom : le module cible `.js` est
//! relu (`jsp::parse`) pour lister ses exports → `import "m.juv"
//! as _im` + `n = _im.n` (ré-export nommé). Module absent,
//! illisible, ou profondeur > 8 (cycle) → namespace seul (v0).

use super::jsj::P;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `export * [as ns] from 'm'` — namespace + liaisons nommées.
pub fn star(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `*`
    p.nl();
    // `export * as ns from 'm'` → namespace seul sous `ns`.
    if p.kw("as") {
        p.i += 1;
        p.nl();
        let T::Id(ns) = p.bump() else {
            return Err("alias de namespace attendu".into());
        };
        let m = super::jspi::from(p)?;
        p.im.push(ns.clone());
        p.exports.push(ns.clone());
        return Ok(vec![super::jspi::jimp(&m, &ns, vec![])]);
    }
    let m = super::jspi::from(p)?;
    let mut names = child_exports(p, &m);
    names.sort();
    names.dedup();
    p.im.push("_im".into());
    p.exports.extend(names.iter().map(|(_, d)| d.clone()));
    Ok(vec![super::jspi::jimp(&m, "_im", names)])
}

/// Exports du module `m` (`x.juv` → `x.js` relu, depth+1) —
/// paires `(nom, nom)` pour `jimp`. Échec → liste vide.
fn child_exports(p: &P, m: &str) -> Vec<(String, String)> {
    if p.depth >= 8 {
        return vec![];
    }
    let f = p.dir.join(m).with_extension("js");
    let Ok(src) = std::fs::read_to_string(&f) else {
        return vec![];
    };
    let Ok((_, ex)) = super::jsp::parse(&src, &p.dir, p.depth + 1)
    else {
        return vec![];
    };
    ex.into_iter().map(|n| (n.clone(), n)).collect()
}

/// Noms liés par les stmts émis d'une déclaration (`Fn`/`Class`
/// → `name` ; `Assign` → cibles `Name`, récursif dans `List`/`Star`).
pub fn decl_names(v: &[Json]) -> Vec<String> {
    let mut out = vec![];
    for st in v {
        match super::pyexpr::tag(st) {
            "Fn" | "Class" => out.push(
                super::pyexpr::s(st, "name").to_string()),
            "Assign" => {
                for t in super::pyexpr::arr(st, "tg") {
                    tg_names(t, &mut out);
                }
            }
            _ => {}
        }
    }
    out
}

fn tg_names(t: &Json, out: &mut Vec<String>) {
    match super::pyexpr::tag(t) {
        "Name" => out.push(super::pyexpr::s(t, "id").to_string()),
        "Star" => tg_names(
            super::pyexpr::get(t, "v").unwrap_or(&Json::Null), out),
        "List" => {
            for e in super::pyexpr::arr(t, "elts") {
                tg_names(e, out);
            }
        }
        _ => {}
    }
}
