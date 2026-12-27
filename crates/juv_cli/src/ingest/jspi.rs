//! Imports/exports JS (`jsp`) : `import 'm'` / `import d` /
//! `import * as ns` / `import {a, b as c}` / `export {…} from` →
//! `JImport` → `import "m.juv" as _im` then `a = _im.a`.

use super::jsj::{js, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;
/// Noyaux Node reconnus (`fs`, `path`, `os`, `node:*`, `fs/promises`).
const NODE_CORE: &[&str] = &[
    "fs", "path", "os", "http", "https", "url", "util", "events",
    "stream", "crypto", "process", "child_process", "querystring",
    "zlib", "assert", "buffer", "net", "readline", "dns", "vm",
    "cluster", "worker_threads", "timers", "console", "module", "sys",
    "tty", "dgram", "string_decoder", "perf_hooks", "async_hooks",
    "inspector", "trace_events", "v8", "wasi", "repl", "domain",
    "punycode",
];

/// Specifier → `"local"` (`./`, `../`, `/`), `"core"` (noyau Node,
/// appels mappés par `jsm4`) ou `"npm"` (package — gate `jsimp`).
pub(super) fn mod_kind(spec: &str) -> &'static str {
    let s = spec.strip_prefix("node:").unwrap_or(spec);
    if s.starts_with("./") || s.starts_with("../") || s.starts_with('/') {
        return "local";
    }
    let first = s.split('/').next().unwrap_or(s);
    if NODE_CORE.contains(&first) { "core" } else { "npm" }
}

/// Specifier local → chemin `.juv` (`./x.js` → `x.juv`).
pub(super) fn local_path(spec: &str) -> String {
    let m = spec.trim_start_matches("./").trim_end_matches(".js");
    if m.ends_with(".juv") { m.into() } else { format!("{m}.juv") }
}

/// `'mod'` — specifier brut ; la conversion `.juv` se fait à
/// l'émission (`local_path`) selon `mod_kind`.
fn mod_path(p: &mut P) -> Result<String, String> {
    p.nl();
    let T::Str(m) = p.bump() else {
        return Err(juv_rt::terr!("module path expected", "chemin de module attendu"));
    };
    Ok(m)
}

/// `JImport{ m, k, as, names:[[src, dst]] }` → stmt Json.
pub(super) fn jimp(m: &str, alias: &str, names: Vec<(String, String)>) -> Json {
    obj("JImport", &[
        ("m", js(m)),
        ("k", js(mod_kind(m))),
        ("as", js(alias)),
        ("names", Json::Arr(names.iter()
            .map(|(s, d)| Json::Arr(vec![js(s), js(d)])).collect()))])
}

/// `import …` — all ES forms except `assert/with`.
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
        if !p.kw("as") { return Err(juv_rt::terr!("'as' expected", "'as' attendu")); }
        p.i += 1;
        let T::Id(ns) = p.bump() else { return Err(juv_rt::terr!("alias expected", "alias attendu")) };
        p.im.push(ns.clone()); // `M.k` → Attr (module, not dict)
        return Ok(jimp(&from(p)?, &ns, vec![]));
    }
    let (mut alias, mut names) = (String::new(), vec![]);
    // `import d` (default export JS) → `d = _im.default`.
    if let T::Id(d) = p.peek().clone() {
        p.i += 1;
        names.push(("default".into(), d));
        alias = "_im".into();
        p.nl();
        if p.at_op(",") { p.i += 1; p.nl(); }
    }
    // `import {a, b as c}`
    if p.at_p(b'{') {
        names = names_brace(p)?;
        if alias.is_empty() {
            alias = "_im".into();
        }
    }
    if alias.is_empty() && names.is_empty() {
        return Err(juv_rt::terr!("import form not supported", "forme d'import non supportée"));
    }
    Ok(jimp(&from(p)?, &alias, names))
}

/// `{a, b as c}` → paires (src, dst) import/export.
fn names_brace(p: &mut P) -> Result<Vec<(String, String)>, String> {
    p.open(b'{')?;
    let mut names = vec![];
    while !p.at_p(b'}') {
        let T::Id(s) = p.bump() else {
            return Err(juv_rt::terr!("imported name expected", "nom importé attendu"));
        };
        p.nl();
        let d = if p.kw("as") {
            p.i += 1;
            let T::Id(d) = p.bump() else { return Err(juv_rt::terr!("alias expected", "alias attendu")) };
            d
        } else { s.clone() };
        names.push((s, d));
        p.nl();
        if !p.at_op(",") { break; }
        p.i += 1;
        p.nl();
    }
    p.close(b'}')?;
    Ok(names)
}

/// mandatory `from 'm'` → `.juv` path.
pub(super) fn from(p: &mut P) -> Result<String, String> {
    p.nl();
    if !p.kw("from") {
        return Err(juv_rt::terr!("'from' expected", "'from' attendu"));
    }
    p.i += 1;
    mod_path(p)
}

/// `export …` — `export <decl>` emits the declaration (top-level
/// importable) ; `export default e` → `default = e`.
pub fn export_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `export`
    p.nl();
    let dflt = p.kw("default");
    if dflt { p.i += 1; }
    if ["function", "class", "async", "let", "const", "var"]
        .iter().any(|k| p.kw(k))
    {
        let mut v = super::jsp::stmt(p)?;
        p.exports.extend(super::jsex::decl_names(&v));
        if dflt {
            // `export default function f` → `default = f`.
            let nm = super::pyexpr::s(&v[0], "name").to_string();
            if !nm.is_empty() {
                v.push(super::jsj::assign(
                    super::jsj::name("default"),
                    super::jsj::name(&nm),
                ));
            }
            p.exports.push("default".into());
        }
        return Ok(v);
    }
    if dflt {
        p.exports.push("default".into());
        return Ok(vec![super::jsj::assign(
            super::jsj::name("default"), super::jse::expr(p)?)]);
    }
    // `export * [as ns] from 'm'` → jsex::star (by name).
    if p.at_op("*") { return super::jsex::star(p); }
    // `export {a,b as c} from 'm'` → jimp ; local → `dst = src`
    // (alias bound for `_im.dst`).
    if p.at_p(b'{') {
        let names = names_brace(p)?;
        p.exports.extend(names.iter().map(|(_, d)| d.clone()));
        if p.kw("from") {
            p.im.push("_im".into());
            return Ok(vec![jimp(&from(p)?, "_im", names)]);
        }
        return Ok(names.iter().filter(|(s, d)| s != d)
            .map(|(s, d)| super::jsj::assign(
                super::jsj::name(d), super::jsj::name(s)))
            .collect());
    }
    super::jsj2::skip_line(p);
    Ok(vec![obj("Import", &[])])
}
