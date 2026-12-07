//! Méthodes d'instance JS → builtins Juv (`jsm::method`) :
//! `a.push(v)` → `push(a, v)`, `s.toUpperCase()` → `upper(s)`,
//! `o.m(…)` non mappée → `o.m(…)` (appel d'attribut).

use super::jsj::{bin, call, cmp, js, obj};
use super::jsm::{args2, ncall, one};
use juv_eval::json_parse::Json;

/// `o?.k` / membre en chaîne optionnelle : `length` → `len`,
/// sinon `o.get("k")` (clé absente → `none` ≈ `undefined` JS).
pub fn oprop(recv: Json, nm: &str) -> Json {
    if nm == "length" {
        return ncall("len", vec![recv]);
    }
    call(obj("Attr", &[("v", recv), ("a", js("get"))]),
         vec![obj("Const", &[("v", js(nm))])])
}

/// `o?.[k]` — clé absente → `none` via `o.get(k)` (objets-dicts).
pub fn osub(recv: Json, k: Json) -> Json {
    call(obj("Attr", &[("v", recv), ("a", js("get"))]), vec![k])
}

/// Callee nu (`f(a)` où f est un Name) — renommages de fonctions
/// globales JS ; inconnu → `f(a)` brut (erreur Juv naturelle).
pub fn callee(f: Json, a: Vec<Json>) -> Json {
    if super::pyexpr::tag(&f) == "Name" {
        match super::pyexpr::s(&f, "id") {
            // `parseInt(s, base)` → `jpint` : préfixe de
            // chiffres dans la base, NaN si aucun.
            "parseInt" => return ncall("jpint", a),
            // `Number`/`parseFloat` → `jnum` : invalide → nan,
            // pas d'erreur (contrairement à `float`).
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
            "Array" => return ncall("list", a),
            _ => {}
        }
    }
    call(f, a)
}

/// `Object.assign(t, s…)` — `update` mute et rend none, JS rend t
/// → `(t if update(t, dmerge(s…)) is none else t)`.
pub fn oassign(a: &[Json]) -> Result<Json, String> {
    let t = a.first().cloned()
        .ok_or_else(|| "Object.assign : args".to_string())?;
    let src = if a.len() > 2 {
        ncall("dmerge", a[1..].to_vec())
    } else {
        one(&a[1..], "assign")?
    };
    let n = obj("Const", &[("v", Json::Null)]);
    Ok(obj("IfExp", &[
        ("test", cmp(ncall("update", vec![t.clone(), src]), "Is", n)),
        ("b", t.clone()), ("o", t)]))
}

/// Table `o.m(…)` — `recv` = receveur, `a` = args déjà lus.
/// `oc` : dans une chaîne `?.`, l'inconnu → `o["m"](…)` (dicts).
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
        "join" | "split" | "startsWith" | "endsWith" | "replace" => {
            ncall(&m.to_lowercase(), args2(recv, a))
        }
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
        // (méthode de classe — la garde de type tranche).
        "get" => super::jsm4::dual(recv.clone(), m, a, &["dict"],
            ncall("get", args2(recv.clone(), a))),
        "has" => super::jsm4::dual(recv.clone(), m, a,
            &["dict", "set", "list", "str"], cmp(one(a, m)?, "In", recv.clone())),
        "flat" => super::jsm3::flat(recv),
        "concat" => bin(recv, "Add", one(a, m)?),
        "keys" => ncall("keys", vec![recv]),
        "values" => ncall("values", vec![recv]),
        "entries" => ncall("items", vec![recv]),
        "hasOwnProperty" => cmp(one(a, m)?, "In", recv),
        // Méthode utilisateur : `Attr` (classes) ou `Sub` (dicts,
        // en chaîne `?.` où le receveur vient d'un objet JS).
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
