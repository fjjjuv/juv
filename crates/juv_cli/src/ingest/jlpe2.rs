//! Atomes + postfixe Julia (T3) : littéraux, `(e)`, `[a,…]`,
//! `Dict(k=>v,…)`, appels `f(…)` (table de routage builtins),
//! index `v[i]` → `lget` (1-base), `x.y` → `jget`, `f.(x)` →
//! `map(f,x)`, `end` en indice → `len(recv)`.

use super::jlp::P;
use super::jsj::*;
use juv_eval::json_parse::Json;

/// Appels Julia → builtins Juv (1:1) ; `x isa T` → type name.
fn route(n: &str) -> Option<&'static str> {
    Some(match n {
        "println" => "print", "print" => "rprint",
        "printstyled" => "print", "show" => "print",
        "display" => "print", "error" => "rpanic",
        "length" | "sizeof" | "ndims" => "len",
        "push!" => "push", "pop!" => "pop",
        "pushfirst!" => "junshift", "popfirst!" => "jshift",
        "append!" => "extend", "empty!" => "rclear",
        "delete!" | "deleteat!" => "del", "insert!" => "insert",
        "string" | "repr" => "str", "Int" | "Int64" | "Int32" => "int",
        "Float64" | "Float32" | "AbstractFloat" => "float",
        "collect" => "list",
        "sum" => "sum", "maximum" => "max", "minimum" => "min",
        "abs" => "abs", "sqrt" => "sqrt", "floor" => "floor",
        "ceil" => "ceil", "round" => "round", "sign" => "sign",
        "uppercase" => "upper", "lowercase" => "lower",
        "split" => "split", "join" => "join", "strip" => "strip",
        "lstrip" => "lstrip", "rstrip" => "rstrip",
        "replace" => "replace", "startswith" => "startswith",
        "endswith" => "endswith", "findfirst" => "find",
        "count" => "count", "titlecase" => "title",
        "keys" => "keys", "values" => "values", "pairs" => "items",
        "haskey" => "has", "get" => "get", "get!" => "get",
        "merge!" => "update", "merge" => "dmerge",
        "sort!" => "sort", "sort" => "sorted",
        "reverse!" | "reverse" => "reverse",
        "unique" => "set", "unique!" => "set",
        "map" => "map", "filter" => "filter", "broadcast" => "map",
        "typeof" | "jtypeof" => "jtypeof",
        "setindex!" => "lset", "getindex" => "lget",
        "sleep" => "sleep", "time" => "clock", "readline" => "input",
        "parse" => "jparse",
        _ => return None,
    })
}

/// `n(args)` — table `route` + formes spéciales.
pub fn call_of(_p: &mut P, n: &str, a: Vec<Json>) -> Result<Json, String> {
    match (n, a.as_slice()) {
        ("println" | "print" | "printstyled" | "show" | "display", _)
            if a.len() > 1 =>
        {
            // `println(a, b)` Julia = concat SANS séparateur →
            // `print(str(a) + str(b))`.
            let mut it = a.into_iter();
            let mut e = call(name("str"), vec![it.next().unwrap()]);
            for x in it {
                e = bin(e, "Add", call(name("str"), vec![x]));
            }
            Ok(call(name(if n == "print" { "rprint" } else { "print" }),
                vec![e]))
        }
        ("parse", [t, s]) => {
            // `parse(Int|Float64, s)` → `int(s)`/`float(s)`.
            let f = match t {
                _ if super::pyexpr::tag(t) == "Name" => {
                    match super::pyexpr::s(t, "id") {
                        "Int" | "Int64" | "Int32" => "int",
                        _ => "float",
                    }
                }
                _ => "jparse",
            };
            Ok(call(name(f), vec![s.clone()]))
        }
        ("zeros" | "ones" | "fill", _) => {
            // `zeros(d…)`/`ones`/`fill(v,d…)` → `n_tensor([d…], x)`.
            let (dims, x) = if n == "fill" {
                (a[1..].to_vec(), a[0].clone())
            } else {
                (a, const0(n == "ones"))
            };
            Ok(call(
                name("n_tensor"),
                vec![obj("List", &[("elts", Json::Arr(dims))]), x],
            ))
        }
        ("isempty", [v]) => {
            Ok(cmp(call(name("len"), vec![v.clone()]), "Eq", const0f()))
        }
        ("enumerate", [v]) => {
            // `enumerate` Julia = 1-base → `zip(1:len, v)`.
            Ok(call(name("zip"), vec![
                call(name("range"), vec![const1(),
                    bin(call(name("len"), vec![v.clone()]),
                        "Add", const1())]),
                v.clone(),
            ]))
        }
        ("occursin", [p2, s]) => {
            Ok(obj("Compare", &[("l", s.clone()),
                ("ops", Json::Arr(vec![js("In")])),
                ("cs", Json::Arr(vec![p2.clone()]))]))
        }
        ("first", [v]) => Ok(call(name("lget"), vec![v.clone(), const1()])),
        ("last", [v]) => Ok(call(name("lget"),
            vec![v.clone(), call(name("len"), vec![v.clone()])])),
        ("eachindex", [v]) => Ok(call(name("range"), vec![
            const1(), bin(call(name("len"), vec![v.clone()]), "Add", const1()),
        ])),
        ("size", [v]) => Ok(call(name("n_shape"), vec![v.clone()])),
        ("iseven" | "isodd", [v]) => {
            // `iseven(x)` → `x % 2 == 0` (`isodd` → `!= 0`).
            let m = bin(v.clone(), "Mod",
                super::jlpe::const_n(2.0));
            Ok(cmp(m, if n == "iseven" { "Eq" } else { "NotEq" },
                const0f()))
        }
        ("range", _) => Ok(call(name("range"), a)),
        ("Dict", _) => Ok(dict_of(a)),
        ("Pair", _) => Ok(a.into_iter().next().unwrap_or(Json::Null)),
        _ => Ok(call(name(route(n).unwrap_or(n)), a)),
    }
}

/// `Dict(k=>v, …)` / `Dict()` → `{"k": v}` (Dict) / `dmerge({})`.
pub(super) fn dict_of(a: Vec<Json>) -> Json {
    let mut ks = vec![];
    let mut vs = vec![];
    for pair in a {
        if let Json::Obj(m) = &pair {
            if super::pyexpr::tag(&pair) == "Pair" {
                ks.push(m["k"].clone());
                vs.push(m["v"].clone());
                continue;
            }
        }
        return call(name("dmerge"), vec![obj("Dict",
            &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))]), pair]);
    }
    obj("Dict", &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))])
}

fn const0(one: bool) -> Json {
    super::jlpe::const_n(if one { 1.0 } else { 0.0 })
}
fn const0f() -> Json {
    super::jlpe::const_n(0.0)
}
fn const1() -> Json {
    super::jlpe::const_n(1.0)
}
