//! Helpers `?.` (`oprop`/`osub`) et callee global (`callee`) —
//! extraits de `jsm2` (méthodes d'instance JS → builtins Juv).

use super::jsj::{call, cmp, js, obj};
use super::jsm::ncall;
use juv_eval::json_parse::Json;

/// `o?.k`: `length` → `len`, else `o.get("k")` (`none` ≈ `undefined`).
pub fn oprop(recv: Json, nm: &str) -> Json {
    if nm == "length" {
        return ncall("len", vec![recv]);
    }
    call(obj("Attr", &[("v", recv), ("a", js("get"))]),
         vec![obj("Const", &[("v", js(nm))])])
}

/// `o?.[k]` — missing key → `none` via `o.get(k)` (dict-objects).
pub fn osub(recv: Json, k: Json) -> Json {
    call(obj("Attr", &[("v", recv), ("a", js("get"))]), vec![k])
}

/// Bare callee (`f(a)` where f is a Name) — global JS fn
/// renames; unknown → raw `f(a)` (natural Juv error).
pub fn callee(f: Json, a: Vec<Json>) -> Json {
    if super::pyexpr::tag(&f) == "Name" {
        match super::pyexpr::s(&f, "id") {
            // `parseInt(s, base)` → `jpint` : préfixe de
            // digits in the base, NaN if none.
            "parseInt" => return ncall("jpint", a),
            // `Number`/`parseFloat` → `jnum`: invalid → nan,
            // no error (unlike `float`).
            "parseFloat" | "Number" => return ncall("jnum", a),
            "String" => return ncall("str", a),
            // `Boolean(x)` → `(true if x else false)` — truthy JS.
            "Boolean" => {
                let x = a.into_iter().next().unwrap_or(Json::Null);
                let (t, f) = (obj("Const", &[("v", Json::Bool(true))]),
                    obj("Const", &[("v", Json::Bool(false))]));
                return obj("IfExp", &[("test", x), ("b", t), ("o", f)]);
            }
            "isNaN" => {
                let x = a.into_iter().next().unwrap_or(Json::Null);
                return cmp(x.clone(), "NotEq", x);
            }
            "Array" => return super::jsm3::arr_lit(a),
            "Date" => return ncall("now", vec![]),
            "RegExp" => return ncall("jre_new", a),
            "Symbol" => return ncall("jsym", a),
            // `fetch(u)` → `http_get(u)` — synchrone (B16). Options
            // (`{method:…}`) non traduites : nom gardé → erreur claire.
            "fetch" if a.len() == 1 => {
                eprintln!("{}", juv_rt::terr!("ingest: fetch → http_get (synchronous, v0)", "ingest : fetch → http_get (synchrone, v0)"));
                return ncall("http_get", a);
            }
            "fetch" => {
                eprintln!("{}", juv_rt::terr!("ingest: fetch options not supported (v0) — call kept", "ingest : options fetch non supportées (v0) — appel conservé"));
            }
            // CommonJS `require("m")` (B5) — même porte que `import` :
            // core → borne (receveur routé par `jsm4`), npm → refus.
            "require" if a.len() == 1 => {
                let m = a.first().and_then(|c| {
                    if super::pyexpr::tag(c) == "Const" {
                        match super::pyexpr::get(c, "v") {
                            Some(Json::Str(m)) => Some(m.clone()),
                            _ => None,
                        }
                    } else { None }
                });
                if let Some(m) = m {
                    match super::jspi::mod_kind(&m) {
                        "core" => return obj("Const",
                            &[("v", Json::Str(m.clone()))]),
                        // npm/local — `jrequire_err` échoue au run
                        // avec le vrai message (callee ne peut pas
                        // propager d'erreur à l'ingest).
                        _ => return ncall("jrequire_err",
                            vec![obj("Const", &[("v", Json::Str(m))])]),
                    }
                }
            }
            _ => {}
        }
    }
    call(f, a)
}
