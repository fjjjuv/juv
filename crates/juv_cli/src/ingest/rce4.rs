//! `if`-expression → `IfExp`, `ident` → bool/none/`Self`/path/
//! `N{…}` littéral → `N(args)` positionnels, `A::m` chemins
//! (`Vec::new`→`[]`, `String::from`→`str`, `Enum::V`→`N_V`).

use super::jsj::{attr, call, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `N { f: v, g, ..rest }` → `N(args)` positionals in declared
/// field order (records the order if unknown).
pub(super) fn struct_lit(p: &mut P, n: &str) -> Result<Json, String> {
    p.p(b'{')?;
    let mut kvs: Vec<(String, Json)> = vec![];
    while !p.at_p(b'}') {
        p.nl();
        if p.at_op("..") {
            return Err(juv_rt::terr!("struct spread `..r` not supported (v0)", "spread `..r` de struct non supporté (v0)"));
        }
        let T::Id(f) = p.bump() else {
            return Err(juv_rt::terr!("struct field expected", "champ de struct attendu"));
        };
        p.nl();
        let v = if p.at_op(":") {
            p.i += 1;
            super::rce::expr(p)?
        } else {
            name(&f) // `N{x}` raccourci
        };
        kvs.push((f, v));
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        } else {
            break;
        }
    }
    p.p(b'}')?;
    let known = p.structs.get(n).cloned().unwrap_or_default();
    let args = if known.is_empty() {
        p.structs.insert(n.into(), kvs.iter().map(|k| k.0.clone()).collect());
        kvs.into_iter().map(|k| k.1).collect()
    } else {
        known
            .iter()
            .map(|f| {
                kvs.iter()
                    .find(|(k, _)| k == f)
                    .map(|(_, v)| v.clone())
                    .unwrap_or(obj("Const", &[("v", Json::Null)]))
            })
            .collect()
    };
    Ok(call(name(n), args))
}

/// `A::B::m` — known tables (`Vec::new`→`[]`…) else
/// `attr(A,"m")` (statique de classe).
pub(super) fn path_expr(p: &mut P, n: &str) -> Result<Json, String> {
    let mut segs = vec![n.to_string()];
    while p.at_op("::") {
        p.i += 1;
        p.nl();
        if p.at_op("<") {
            let _ = super::rce3::skip_turbo(p); // turbofish `::<T>`
        }
        let T::Id(s) = p.bump() else {
            return Err(juv_rt::terr!("path segment expected", "segment de chemin attendu"));
        };
        segs.push(s);
    }
    p.nl();
    if segs.len() >= 2 && p.at_p(b'{') && p.nosl == 0 {
        let last = segs.last().unwrap().clone();
        return struct_lit(p, &last);
    }
    let t = segs[segs.len() - 2].as_str();
    let m = segs.last().unwrap().as_str();
    if segs.len() == 2 && p.enums.contains(t) {
        return Ok(name(&format!("{t}_{m}")));
    }
    match (t, m) {
        ("Vec", "new") =>
            Ok(obj("List", &[("elts", Json::Arr(vec![]))])),
        ("String", "new") =>
            Ok(obj("Const", &[("v", Json::Str("".into()))])),
        ("String", "from") | ("str", "from") =>
            Ok(name("str")), // `String::from(s)` → `str(s)`
        ("HashMap", "new") | ("BTreeMap", "new") =>
            Ok(obj("Dict", &[("ks", Json::Arr(vec![])),
                ("vs", Json::Arr(vec![]))])),
        ("HashSet", "new") | ("BTreeSet", "new") =>
            Ok(call(name("set"), vec![])),
        ("Option", "Some") | ("Option", "None") | ("Result", "Ok")
        | ("Result", "Err") => Ok(name(m)),
        _ => {
            let t = if t == "Self" {
                p.imps.last().cloned().unwrap_or_else(|| t.into())
            } else {
                t.to_string()
            };
            Ok(attr(name(&t), m))
        }
    }
}

/// `ident` : booléens, `Self`, chemin `A::b`, `N{…}` littéral,
/// `m!` macro → rce2b, else `Name`.
pub(super) fn ident_expr(p: &mut P, n: String) -> Result<Json, String> {
    match n.as_str() {
        "true" => return Ok(obj("Const", &[("v", Json::Bool(true))])),
        "false" => return Ok(obj("Const", &[("v", Json::Bool(false))])),
        "None" => return Ok(obj("Const", &[("v", Json::Null)])),
        _ => {}
    }
    if p.at_op("!") {
        return super::rce2b::mac(p, &n);
    }
    if p.at_op("::") {
        return path_expr(p, &n);
    }
    p.nl();
    if p.at_p(b'{') && p.nosl == 0 {
        return struct_lit(p, &n);
    }
    Ok(name(&n))
}

