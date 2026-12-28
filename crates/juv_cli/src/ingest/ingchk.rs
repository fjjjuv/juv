//! Refus post-parse génériques (N36/N37/N44/N53) — dispatch par
//! extension + scans AST : noms/méthodes sans équivalent juv →
//! erreur nommée AVANT émission (jamais de `nom inconnu` au run).

use juv_eval::json_parse::Json;

/// Extension → famille d'AST ; `None` = extension non supportée
/// (`.txt` & co tombaient silencieusement dans le parseur Python).
pub fn kind_of(path: &str) -> Option<&'static str> {
    for (e, k) in [
        (".js", "js"), (".ts", "js"), (".tsx", "js"), (".mjs", "js"), (".cjs", "js"),
        (".lua", "lua"), (".c", "c"), (".h", "c"), (".rs", "rs"), (".jl", "jl"),
        (".r", "r"), (".R", "r"), (".ex", "ex"), (".exs", "ex"),
        (".py", "py"), (".pyw", "py"), (".pyi", "py"),
    ] {
        if path.ends_with(e) {
            return Some(k);
        }
    }
    None
}

/// Noms refusés par langue (N36 metatables Lua, N37 `factorial`
/// Julia) + `__*` réservé Lua (metamethods `__index`…).
const BAN_LUA: &[&str] = &[
    "setmetatable", "getmetatable", "rawget", "rawset", "rawequal", "rawlen",
];
const BAN_JL: &[&str] = &["factorial"];

/// `.lua`/`.jl` : erreur nommée si un nom/métaméthode banni apparaît.
pub fn check(j: &Json, kind: &str) -> Result<(), String> {
    let (ban, dunder) = match kind {
        "lua" => (&BAN_LUA[..], true),
        "jl" => (&BAN_JL[..], false),
        _ => return Ok(()),
    };
    let mut bad = Vec::new();
    scan(j, ban, dunder, &mut bad);
    if bad.is_empty() {
        return Ok(());
    }
    bad.sort();
    bad.dedup();
    Err(juv_rt::terr!(
        "ingest: unsupported construct(s): {list} — no juv equivalent (v0)",
        "ingest : construction(s) non supportée(s) : {list} — pas d'équivalent juv (v0)",
        list = bad.join(", ")
    ))
}

/// `j[k]` si chaîne, `None` sinon.
fn s<'a>(j: &'a Json, k: &str) -> Option<&'a str> {
    match j {
        Json::Obj(o) => o.get(k).and_then(|v| match v {
            Json::Str(x) => Some(x.as_str()),
            _ => None,
        }),
        _ => None,
    }
}

/// Collecte `Name{id}` et `Call{Attr{a}}` ∈ ban ; `dunder` ajoute
/// les `__*` (noms ET valeurs chaîne — clefs de metatable).
fn scan(j: &Json, ban: &[&str], dunder: bool, bad: &mut Vec<String>) {
    if let Json::Obj(m) = j {
        if s(j, "t") == Some("Name") {
            if let Some(id) = s(j, "id") {
                if ban.contains(&id) || (dunder && id.starts_with("__")) {
                    bad.push(id.to_string());
                }
            }
        }
        if s(j, "t") == Some("Call") {
            if let Some(Json::Obj(f)) = m.get("f") {
                let fs = |k: &str| f.get(k).and_then(|v| match v {
                    Json::Str(x) => Some(x.as_str()),
                    _ => None,
                });
                if let (Some("Attr"), Some(a)) = (fs("t"), fs("a")) {
                    if ban.contains(&a) || (dunder && a.starts_with("__")) {
                        bad.push(format!(".{a}(…)"));
                    }
                }
            }
        }
        if dunder && matches!(s(j, "t"), Some("Const" | "Str")) {
            if let Some(v) = s(j, "v") {
                if v.starts_with("__") && v.len() <= 12 && v.is_ascii() {
                    bad.push(format!("`{v}`"));
                }
            }
        }
        for v in m.values() {
            scan(v, ban, dunder, bad);
        }
    } else if let Json::Arr(vs) = j {
        vs.iter().for_each(|v| scan(v, ban, dunder, bad));
    }
}

/// `require('m')` CommonJS → specifier. Le parseur réécrit déjà
/// les non-core en `jrequire_err` (N53 : refus à l'ingest plutôt
/// qu'erreur différée — local inclus, jamais fonctionnel).
pub fn require_specs(j: &Json, out: &mut Vec<String>) {
    if let Json::Obj(m) = j {
        let req = matches!(m.get("t"), Some(Json::Str(t)) if t == "Call")
            && matches!(m.get("f"), Some(Json::Obj(f))
                if matches!(f.get("t"), Some(Json::Str(t)) if t == "Name")
                    && matches!(f.get("id"), Some(Json::Str(i))
                        if i == "jrequire_err" || i == "require"));
        if req {
            if let Some(Json::Arr(a)) = m.get("a") {
                if let Some(Json::Obj(c)) = a.first() {
                    if let (Some(Json::Str(t)), Some(Json::Str(s))) = (c.get("t"), c.get("v")) {
                        if t == "Const" && super::jspi::mod_kind(s) != "core" {
                            out.push(s.trim_start_matches("./").to_string());
                        }
                    }
                }
            }
        }
        for v in m.values() {
            require_specs(v, out);
        }
    } else if let Json::Arr(vs) = j {
        vs.iter().for_each(|v| require_specs(v, out));
    }
}
