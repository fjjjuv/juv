//! Appels Elixir — `arg` (`k: v` → Pair, `^x` pin effacé),
//! `call_of` : `M.f` routage (`IO.puts`→print, `Enum.map(it,f)`
//! →`map(f,it)` swap, `String.*`, `List.*`, `Map.*`, `:math.*`,
//! `length`/`hd`/`tl`/`elem`/`inspect`/`is_*`/`div`/`rem`/`abs`…).

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// Plus grand `&N` (`Name(_aN)`) dans `e` — 0 sinon (capture `&`).
pub(super) fn max_cap(j: &Json) -> usize {
    let self_n = match j {
        Json::Obj(o)
            if matches!(o.get("t"), Some(Json::Str(t)) if t == "Name") =>
        {
            o.get("id")
                .and_then(|i| match i {
                    Json::Str(s) => s
                        .strip_prefix("_a")
                        .and_then(|d| d.parse::<usize>().ok()),
                    _ => None,
                })
                .unwrap_or(0)
        }
        _ => 0,
    };
    let kids = match j {
        Json::Obj(o) => o.values().map(max_cap).max().unwrap_or(0),
        Json::Arr(a) => a.iter().map(max_cap).max().unwrap_or(0),
        _ => 0,
    };
    self_n.max(kids)
}

/// Call argument: `k: v` → `Pair` node; else expr.
pub fn arg(p: &mut P) -> Result<Json, String> {
    if let super::jsl::T::Id(k) = p.peek().clone() {
        if matches!(p.at(1), super::jsl::T::Op(o) if *o == ":")
            && !k.starts_with(':')
        {
            p.i += 2;
            let v = super::elpe::expr(p, 0)?;
            return Ok(obj("Pair",
                &[("k", obj("Const", &[("v", Json::Str(k))])), ("v", v)]));
        }
    }
    super::elpe::expr(p, 0)
}

/// Call name: direct `Name` (`M.f` already fused into atom).
pub fn name_of(e: &Json) -> String {
    use super::pyexpr::{s, tag};
    if tag(e) == "Name" {
        return s(e, "id").to_string();
    }
    "_call".into()
}

/// `f(args)` — `e` = callee (Name `M.f`, `jget`, lambda…).
pub fn call_of(e: &Json, a: Vec<Json>) -> Result<Json, String> {
    let n = name_of(e);
    let one = || {
        a.first().cloned().unwrap_or_else(|| obj("Const", &[("v", Json::Null)]))
    };
    Ok(match (n.as_str(), a.as_slice()) {
        ("IO.puts" | "IO.inspect" | "IO.warn", _) =>
            call(name("print"), vec![one()]),
        ("IO.gets" | "IO.read", _) => call(name("input"), a),
        ("IO.write" | "IO.binwrite", _) => call(name("rprint0"), vec![one()]),
        ("Enum.map" | "Enum.map_join", [v, f, ..]) =>
            call(name("map"), vec![f.clone(), v.clone()]),
        ("Enum.filter" | "Enum.reject", [v, f, ..]) =>
            call(name("filter"), vec![f.clone(), v.clone()]),
        ("Enum.reduce", [v, i0, f, ..]) =>
            call(name("reduce"), vec![f.clone(), i0.clone(), v.clone()]),
        ("Enum.reduce", [v, f]) =>
            call(name("reduce"), vec![f.clone(), v.clone()]),
        ("Enum.each", [v, f, ..]) =>
            call(name("map"), vec![f.clone(), v.clone()]),
        ("Enum.sum", [v, ..]) => call(name("sum"), vec![v.clone()]),
        ("Enum.count" | "Enum.length", [v, ..]) =>
            call(name("len"), vec![v.clone()]),
        ("Enum.at" | "Enum.fetch!", [v, i, ..]) =>
            obj("Sub", &[("v", v.clone()), ("s", i.clone())]),
        ("Enum.first" | "hd", [v, ..]) =>
            obj("Sub", &[("v", v.clone()), ("s", obj("Const", &[("v", jn(0.0))]))]),
        ("Enum.last", [v, ..]) =>
            obj("Sub", &[("v", v.clone()),
                ("s", bin(obj("Const", &[("v", jn(0.0))]),
                    "Sub", obj("Const", &[("v", jn(1.0))])))]),
        ("Enum.join", [v, s, ..]) =>
            call(name("join"), vec![v.clone(), s.clone()]),
        ("Enum.join", [v]) => call(name("join"), vec![v.clone()]),
        ("Enum.reverse" | "Enum.reverse_sort", [v, ..]) =>
            call(name("reverse"), vec![v.clone()]),
        ("Enum.sort" | "Enum.sort_by" | "Enum.uniq" | "Enum.dedup",
            [v, ..]) => call(name("sorted"), vec![v.clone()]),
        ("Enum.take" | "Enum.take_random", [v, n2, ..]) =>
            obj("Sub", &[("v", v.clone()), ("s", obj("Slice",
                &[("lo", Json::Null), ("hi", n2.clone()),
                  ("st", Json::Null)]))]),
        ("Enum.drop", [v, n2, ..]) =>
            obj("Sub", &[("v", v.clone()), ("s", obj("Slice",
                &[("lo", n2.clone()), ("hi", Json::Null),
                  ("st", Json::Null)]))]),
        ("Enum.concat" | "Kernel.++", [x, y, ..]) =>
            bin(x.clone(), "Add", y.clone()),
        ("Enum.empty?", [v, ..]) =>
            cmp(call(name("len"), vec![v.clone()]),
                "Eq", obj("Const", &[("v", jn(0.0))])),
        ("Enum.any?", [v, ..]) =>
            cmp(call(name("len"), vec![v.clone()]),
                "Gt", obj("Const", &[("v", jn(0.0))])),
        ("Enum.member?" | "Kernel.in", [v, x, ..]) =>
            cmp(x.clone(), "In", v.clone()),
        ("Enum.min" | "Enum.min_by", [v, ..]) =>
            call(name("min"), vec![v.clone()]),
        ("Enum.max" | "Enum.max_by", [v, ..]) =>
            call(name("max"), vec![v.clone()]),
        ("Enum.zip", [x, y, ..]) =>
            call(name("zip"), vec![x.clone(), y.clone()]),
        ("Enum.with_index", [v, ..]) =>
            call(name("enumerate"), vec![v.clone()]),
        ("Enum.to_list" | "Enum.into" | "List.wrap", [v, ..]) =>
            call(name("list"), vec![v.clone()]),
        ("Enum.find" | "Enum.find_value" | "Enum.find_index", [v, f, ..]) =>
            obj("Sub", &[("v", call(name("filter"),
                vec![f.clone(), v.clone()])),
                ("s", obj("Const", &[("v", jn(0.0))]))]),
        ("Enum.split", [v, n2, ..]) =>
            obj("List", &[("elts", Json::Arr(vec![
                obj("Sub", &[("v", v.clone()), ("s", obj("Slice",
                    &[("lo", Json::Null), ("hi", n2.clone()),
                      ("st", Json::Null)]))]),
                obj("Sub", &[("v", v.clone()), ("s", obj("Slice",
                    &[("lo", n2.clone()), ("hi", Json::Null),
                      ("st", Json::Null)]))]),
            ]))]),
        // `flat_map(v,f)` = concat of lists → `reduce(+, map)`.
        ("Enum.flat_map", [v, f, ..]) =>
            call(name("reduce"), vec![
                obj("Lambda", &[("args", Json::Arr(vec![
                        js("_a"), js("_b")])),
                    ("v", bin(name("_a"), "Add", name("_b")))]),
                obj("List", &[("elts", Json::Arr(vec![]))]),
                call(name("map"), vec![f.clone(), v.clone()]),
            ]),
        _ => super::elpe5::route(&n, e, a)?,
    })
}
