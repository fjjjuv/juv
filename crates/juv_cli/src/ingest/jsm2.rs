//! Méthodes d'instance JS → builtins Juv (`jsm::method`) :
//! `a.push(v)` → `push(a, v)`, `s.toUpperCase()` → `upper(s)`,
//! unmapped `o.m(…)` → `o.m(…)` (attribute call).

use super::jsj::{bin, call, cmp, js, obj};
use super::jsm::{args2, ncall, one};
use juv_eval::json_parse::Json;

pub use super::jsm2b::{callee, oprop, osub};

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
