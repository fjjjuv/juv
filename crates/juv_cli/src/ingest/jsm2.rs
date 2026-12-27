//! Méthodes d'instance JS → builtins Juv (`jsm::method`) :
//! `a.push(v)` → `push(a, v)`, `s.toUpperCase()` → `upper(s)`,
//! unmapped `o.m(…)` → `o.m(…)` (attribute call).

use super::jsj::{bin, call, cmp, js, obj};
use super::jsm::{args2, ncall, one};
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

/// `o.m(…)` table — `recv` = receiver, `a` = args already read.
/// `oc`: inside a `?.` chain, unknown → `o["m"](…)` (dicts).
pub fn inst(
    recv: Json,
    m: &str,
    a: &[Json],
    oc: bool,
) -> Result<Json, String> {
    Ok(match m {
        "push" => ncall("push", vec![recv, one(a, m)?]),
        "pop" => ncall("pop", vec![recv]),
        "valueOf" => recv,
        "includes" => cmp(one(a, m)?, "In", recv),
        "indexOf" => ncall("index", vec![recv, one(a, m)?]),
        "join" | "startsWith" | "endsWith" => {
            ncall(&m.to_lowercase(), args2(recv, a))
        }
        // Regex + literal: `jreplace` decides on the type
        // (JS `replace` str = 1ʳᵉ occurrence, `replaceAll` = toutes).
        "split" | "test" | "exec" | "match" | "matchAll" | "search"
        | "replace" | "replaceAll" => {
            return Ok(super::jsm5::rem(recv, m, a));
        }
        // JS mutations (in place + return value) → `j*`.
        "shift" => ncall("jshift", vec![recv]),
        "unshift" => ncall("junshift", args2(recv, a)),
        "splice" => ncall("jsplice", args2(recv, a)),
        "fill" => ncall("jfill", args2(recv, a)),
        "lastIndexOf" => ncall("jlindex", args2(recv, a)),
        "flatMap" => super::jsm3::flat(super::jsm3::map(recv, one(a, m)?)),
        "toUpperCase" => ncall("upper", vec![recv]),
        "toLowerCase" => ncall("lower", vec![recv]),
        "trim" => ncall("strip", vec![recv]),
        "trimStart" | "trimLeft" => ncall("lstrip", vec![recv]),
        "trimEnd" | "trimRight" => ncall("rstrip", vec![recv]),
        "repeat" => bin(recv, "Mult", one(a, m)?),
        "charAt" | "at" => obj("Sub", &[("v", recv), ("s", one(a, m)?)]),
        "charCodeAt" => {
            ncall("ord", vec![obj("Sub", &[("v", recv), ("s", one(a, m)?)])])
        }
        "toString" => {
            // `v.toString(base)` → `jradix` ; nu → `str`.
            if a.is_empty() { ncall("str", vec![recv]) }
            else { ncall("jradix", vec![recv, a[0].clone()]) }
        }
        "toFixed" => ncall("jfixed", args2(recv, a)),
        "map" => super::jsm3::map(recv, one(a, m)?),
        "filter" => ncall("filter", vec![one(a, m)?, recv]),
        "reduce" => {
            let mut v = vec![one(a, m)?, recv];
            if a.len() > 1 {
                v.push(a[1].clone());
            }
            ncall("reduce", v)
        }
        "forEach" => return Ok(ncall("__forEach", vec![recv, one(a, m)?])),
        "some" => ncall("any", vec![ncall("map", vec![one(a, m)?, recv])]),
        "every" => ncall("all", vec![ncall("map", vec![one(a, m)?, recv])]),
        // Désucrages composés → `jsm3`.
        "sort" => super::jsm3::sort(recv),
        "reverse" => super::jsm3::reverse(recv),
        "slice" | "substring" => super::jsm3::slice(recv, a),
        "find" | "findIndex" => super::jsm3::find(recv, m, one(a, m)?),
        "padStart" => super::jsm3::pad(recv, a, false),
        "padEnd" => super::jsm3::pad(recv, a, true),
        // Map/Set : `set`→update-wrap, `add`→add-wrap, `delete`
        //→`del` bool, `get`→get(d,k[,d]), `has`→`in`.
        "set" | "add" | "delete" => return super::jsm3::mset(recv, a, m),
        // `m.get(k[,d])` — dict → `get`, autre → `m.get(…)`
        // (class method — the type guard decides).
        "get" => super::jsm4::dual(recv.clone(), m, a, &["dict"],
            ncall("get", args2(recv.clone(), a))),
        "has" => super::jsm4::dual(recv.clone(), m, a,
            &["dict", "set", "list", "str"], cmp(one(a, m)?, "In", recv.clone())),
        // `it.next()` → `jnext` (dict `{_it,_i}`); else method.
        "next" => super::jsm4::dual(recv.clone(), m, a, &["dict"],
            ncall("jnext", vec![recv.clone()])),
        "flat" => super::jsm3::flat(recv),
        "concat" => bin(recv, "Add", one(a, m)?),
        "keys" => ncall("keys", vec![recv]),
        "values" => ncall("values", vec![recv]),
        "entries" => ncall("items", vec![recv]),
        "hasOwnProperty" => cmp(one(a, m)?, "In", recv),
        // Méthode utilisateur : `Attr` (classes) ou `Sub` (dicts,
        // in a `?.` chain where the receiver comes from a JS object).
        _ => call(
            if oc {
                obj("Sub", &[("v", recv), ("s", obj("Const", &[("v", js(m))]))])
            } else {
                obj("Attr", &[("v", recv), ("a", js(m))])
            },
            a.to_vec(),
        ),
    })
}
