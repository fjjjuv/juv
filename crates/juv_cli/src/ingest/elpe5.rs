//! Table de routage `M.f` Elixir (extraite `elpe4`, ≤150) :
//! `String.*`/`List.*`/`Map.*`/`Kernel.*`/`:math.*`/`:lists.*`/
//! `:maps.*`/`Integer.*`/`Float.*`/`is_*`/`div`/`rem`/`abs`…
//! Noms non routés → appel brut `call(f, a)` (fn utilisateur).

use super::jsj::*;
use juv_eval::json_parse::Json;

/// `type(v) == "t"` — factorise les prédicats `is_*`/`Kernel.is_*`.
fn tycmp(v: &Json, t: &str) -> Json {
    cmp(call(name("type"), vec![v.clone()]), "Eq",
        obj("Const", &[("v", Json::Str(t.into()))]))
}

/// `f(args)` — `e` = callee ; `n` = nom fusionné `M.f`.
pub fn route(n: &str, e: &Json, a: Vec<Json>) -> Result<Json, String> {
    Ok(match (n, a.as_slice()) {
        ("String.length" | "Kernel.length" | "String.size" | "length",
            [v, ..]) => call(name("len"), vec![v.clone()]),
        ("String.upcase", [v, ..]) =>
            call(name("upper"), vec![v.clone()]),
        ("String.capitalize", [v, ..]) =>
            call(name("capitalize"), vec![v.clone()]),
        ("String.downcase", [v, ..]) =>
            call(name("lower"), vec![v.clone()]),
        ("String.trim", [v, ..]) =>
            call(name("strip"), vec![v.clone()]),
        ("String.trim_leading", [v, ..]) =>
            call(name("lstrip"), vec![v.clone()]),
        ("String.trim_trailing", [v, ..]) =>
            call(name("rstrip"), vec![v.clone()]),
        ("String.split", [..]) =>
            call(name("split"), a.to_vec()),
        ("String.replace", [v, f, t, ..]) =>
            call(name("replace"), vec![v.clone(), f.clone(), t.clone()]),
        ("String.contains?", [v, w, ..]) =>
            cmp(w.clone(), "In", v.clone()),
        ("String.starts_with?", [v, w, ..]) =>
            call(name("startswith"), vec![v.clone(), w.clone()]),
        ("String.ends_with?", [v, w, ..]) =>
            call(name("endswith"), vec![v.clone(), w.clone()]),
        ("String.duplicate", [v, n2, ..]) =>
            bin(v.clone(), "Mult", n2.clone()),
        ("String.at" | "String.slice", [v, i, ..]) =>
            obj("Sub", &[("v", v.clone()), ("s", i.clone())]),
        ("String.reverse", [v, ..]) =>
            call(name("reverse"), vec![v.clone()]),
        ("String.to_integer" | "String.parse", [v, ..]) =>
            call(name("int"), vec![v.clone()]),
        ("String.to_float", [v, ..]) =>
            call(name("float"), vec![v.clone()]),
        ("List.first" | "Kernel.hd", [v, ..]) =>
            obj("Sub", &[("v", v.clone()), ("s", obj("Const", &[("v", jn(0.0))]))]),
        ("List.last", [v, ..]) =>
            obj("Sub", &[("v", v.clone()),
                ("s", obj("UnOp", &[("op", js("USub")),
                    ("v", obj("Const", &[("v", jn(1.0))]))]))]),
        ("Kernel.tl" | "tl", [v]) =>
            obj("Sub", &[("v", v.clone()), ("s", obj("Slice",
                &[("lo", obj("Const", &[("v", jn(1.0))])),
                  ("hi", Json::Null), ("st", Json::Null)]))]),
        ("Kernel.elem" | "elem", [t, i, ..]) =>
            obj("Sub", &[("v", t.clone()), ("s", i.clone())]),
        ("Map.get" | "Kernel.get_in", [m, k, ..]) =>
            obj("Sub", &[("v", m.clone()), ("s", k.clone())]),
        ("Map.put" | "Map.replace!" | "Kernel.put_elem", [m, k, v, ..]) =>
            call(name("jset"), vec![m.clone(), k.clone(), v.clone()]),
        ("Map.keys", [m, ..]) => call(name("keys"), vec![m.clone()]),
        ("Map.values", [m, ..]) => call(name("values"), vec![m.clone()]),
        ("Map.has_key?" | "Kernel.is_map_key", [m, k, ..]) =>
            cmp(k.clone(), "In", call(name("keys"), vec![m.clone()])),
        ("Map.fetch!" | "Map.fetch", [m, k, ..]) =>
            obj("Sub", &[("v", m.clone()), ("s", k.clone())]),
        ("Map.merge", [x, y, ..]) =>
            call(name("dmerge"), vec![x.clone(), y.clone()]),
        ("Map.to_list", [m, ..]) => call(name("items"), vec![m.clone()]),
        ("Kernel.div" | "div", [x, y, ..]) =>
            bin(x.clone(), "FloorDiv", y.clone()),
        ("Kernel.rem" | "rem" | "Integer.mod", [x, y, ..]) =>
            bin(x.clone(), "Mod", y.clone()),
        ("Kernel.abs" | "abs", [v, ..]) => call(name("abs"), vec![v.clone()]),
        ("Kernel.max" | "max", [x, y, ..]) =>
            call(name("max"), vec![x.clone(), y.clone()]),
        ("Kernel.min" | "min", [x, y, ..]) =>
            call(name("min"), vec![x.clone(), y.clone()]),
        ("Kernel.round" | "Float.round" | "round", [v, ..]) =>
            call(name("round"), vec![v.clone()]),
        ("Kernel.trunc" | "trunc", [v, ..]) =>
            call(name("int"), vec![v.clone()]),
        ("Kernel.to_string" | "to_string" | "inspect" | "Kernel.inspect",
            [v, ..]) => call(name("str"), vec![v.clone()]),
        ("Kernel.to_charlist" | "to_charlist", [v, ..]) =>
            call(name("str"), vec![v.clone()]),
        ("Kernel.is_binary" | "is_binary" | "Kernel.is_bitstring" |
         "Kernel.is_atom" | "is_atom", [v, ..]) => tycmp(v, "str"),
        ("Kernel.is_boolean" | "is_boolean", [v, ..]) => tycmp(v, "bool"),
        ("Kernel.is_integer" | "is_integer", [v, ..]) => tycmp(v, "int"),
        ("Kernel.is_float" | "is_float", [v, ..]) => tycmp(v, "float"),
        ("Kernel.is_number" | "is_number", [v, ..]) =>
            cmp(call(name("type"), vec![v.clone()]), "In",
                obj("List", &[("elts", Json::Arr(vec![
                    obj("Const", &[("v", Json::Str("int".into()))]),
                    obj("Const", &[("v", Json::Str("float".into()))]),
                ]))])),
        ("Kernel.is_list" | "is_list" | "Kernel.is_tuple" | "is_tuple",
            [v, ..]) => tycmp(v, "list"),
        ("Kernel.is_map" | "is_map", [v, ..]) => tycmp(v, "dict"),
        ("Kernel.is_nil" | "is_nil", [v, ..]) =>
            cmp(v.clone(), "Eq", obj("Const", &[("v", Json::Null)])),
        ("Kernel.is_function" | "is_function" | "Kernel.is_pid" | "is_pid",
            [v, ..]) => tycmp(v, "fn"),
        ("Integer.is_even", [v, ..]) =>
            cmp(bin(v.clone(), "Mod", obj("Const", &[("v", jn(2.0))])),
                "Eq", obj("Const", &[("v", jn(0.0))])),
        ("Integer.is_odd", [v, ..]) =>
            cmp(bin(v.clone(), "Mod", obj("Const", &[("v", jn(2.0))])),
                "Eq", obj("Const", &[("v", jn(1.0))])),
        ("Integer.is_positive", [v, ..]) =>
            cmp(v.clone(), "Gt", obj("Const", &[("v", jn(0.0))])),
        ("Integer.to_string" | "Integer.to_charlist" | "Float.to_string",
            [v, ..]) => call(name("str"), vec![v.clone()]),
        ("Integer.parse", [v, ..]) =>
            obj("List", &[("elts", Json::Arr(vec![
                call(name("int"), vec![v.clone()]),
                obj("Const", &[("v", Json::Str("".into()))]),
            ]))]),
        (":math.sqrt", [v, ..]) => call(name("sqrt"), vec![v.clone()]),
        (":math.floor", [v, ..]) =>
            call(name("floor"), vec![v.clone()]),
        (":math.ceil" | ":math.ceil_unchecked", [v, ..]) =>
            call(name("ceil"), vec![v.clone()]),
        (":math.pow", [x, y, ..]) => bin(x.clone(), "Pow", y.clone()),
        (":math.pi", _) => obj("Const",
            &[("v", jn(3.141592653589793))]),
        (":math.tau", _) => obj("Const",
            &[("v", jn(6.283185307179586))]),
        ("Kernel.send" | "send" | "self" | "Kernel.self" | "spawn" |
         "Kernel.spawn" | "Process.sleep" | "exit" | "Kernel.exit",
            _) => call(e.clone(), a), // stubs v0 — runtime erreur
        _ => call(e.clone(), a),     // fn utilisateur / autre M.f
    })
}
