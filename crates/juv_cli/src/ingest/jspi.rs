//! Imports JS (`jsp`) : `import 'm'` / `import d from 'm'` /
//! `import * as ns` / `import {a, b as c}` → `JImport` émis
//! `import "m.juv" as _im` puis `a = _im.a`. `./m`→`m.juv`.

use super::jsj::{js, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `'mod'` ou `'./a/b'` → `a/b.juv` (extension ajoutée ; `.js`
/// devient `.juv`, `.juv` déjà présent est conservé).
fn mod_path(p: &mut P) -> Result<String, String> {
    p.nl();
    let T::Str(m) = p.bump() else {
        return Err("chemin de module attendu".into());
    };
    let m = m.trim_start_matches("./").trim_end_matches(".js");
    Ok(if m.ends_with(".juv") { m.into() } else { format!("{m}.juv") })
}

/// `jimport{ m, as, names:[[src, dst]] }` → stmt Json.
fn jimp(m: &str, alias: &str, names: Vec<(String, String)>) -> Json {
    obj("JImport", &[
        ("m", js(m)),
        ("as", js(alias)),
        ("names", Json::Arr(names.iter()
            .map(|(s, d)| Json::Arr(vec![js(s), js(d)])).collect()))])
}

/// `import …` — toutes les formes ES sauf `assert/with`.
pub fn import_(p: &mut P) -> Result<Json, String> {
    p.i += 1; // `import`
    p.nl();
    // `import 'm'` — effet de bord.
    if let T::Str(_) = p.peek() {
        return Ok(jimp(&mod_path(p)?, "", vec![]));
    }
    // `import * as ns from 'm'`
    if p.at_op("*") {
        p.i += 1;
        p.nl();
        if !p.kw("as") {
            return Err("'as' attendu après '*'".into());
        }
        p.i += 1;
        let T::Id(ns) = p.bump() else { return Err("alias attendu".into()) };
        p.im.push(ns.clone()); // `M.k` → Attr (module, pas dict)
        return Ok(jimp(&from(p)?, &ns, vec![]));
    }
    let mut alias = String::new();
    let mut names = vec![];
    // `import d` (default export JS) → `d = _im.default`.
    if let T::Id(d) = p.peek().clone() {
        p.i += 1;
        names.push(("default".into(), d));
        alias = "_im".into();
        p.nl();
        if p.at_op(",") {
            p.i += 1;
            p.nl();
        }
    }
    // `import {a, b as c}`
    if p.at_p(b'{') {
        p.open(b'{')?;
        if alias.is_empty() {
            alias = "_im".into();
        }
        while !p.at_p(b'}') {
            let T::Id(s) = p.bump() else { return Err("nom importé attendu".into()) };
            p.nl();
            let d = if p.kw("as") {
                p.i += 1;
                let T::Id(d) = p.bump() else { return Err("alias attendu".into()) };
                d
            } else {
                s.clone()
            };
            names.push((s, d));
            p.nl();
            if !p.at_op(",") {
                break;
            }
            p.i += 1;
            p.nl();
        }
        p.close(b'}')?;
    }
    if alias.is_empty() && names.is_empty() {
        return Err("forme d'import non supportée".into());
    }
    Ok(jimp(&from(p)?, &alias, names))
}

/// `from 'm'` obligatoire.
fn from(p: &mut P) -> Result<String, String> {
    p.nl();
    if !p.kw("from") {
        return Err("'from' attendu".into());
    }
    p.i += 1;
    mod_path(p)
}

/// `export …` — `export <decl>` émet la déclaration (le top-level
/// Juv est déjà importable) ; `export default e` → `default = e`
/// (`import d from` lit `_im.default`) ; `export {a}`/`export *`
/// → commentaire.
pub fn export_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `export`
    p.nl();
    let dflt = if p.kw("default") {
        p.i += 1;
        true
    } else {
        false
    };
    if ["function", "class", "async", "let", "const", "var"]
        .iter()
        .any(|k| p.kw(k))
    {
        let mut v = super::jsp::stmt(p)?;
        if dflt {
            // `export default function f` → `default = f`.
            let nm = super::pyexpr::s(&v[0], "name").to_string();
            if !nm.is_empty() {
                v.push(super::jsj::assign(
                    super::jsj::name("default"),
                    super::jsj::name(&nm),
                ));
            }
        }
        return Ok(v);
    }
    if dflt {
        return Ok(vec![super::jsj::assign(
            super::jsj::name("default"),
            super::jse::expr(p)?,
        )]);
    }
    // `export * from 'm'` → `import "m.juv" as _im` : le module
    // est chargé et son namespace accessible (ré-export par nom
    // impossible sans introspection des membres — v0).
    if p.at_op("*") {
        p.i += 1;
        p.im.push("_im".into()); // namespace module → `_im.x` = Attr
        return Ok(vec![jimp(&from(p)?, "_im", vec![])]);
    }
    super::jsj2::skip_line(p);
    Ok(vec![obj("Import", &[])])
}
