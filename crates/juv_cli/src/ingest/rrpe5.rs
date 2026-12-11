//! Routage R (T3) — `route` (table) + `seq_of` (`seq`/`seq_len`
//! with `by`) + `is.*`/`as.*` erased or typed — extracted `rrpe4`.

use super::jsj::*;
use juv_eval::json_parse::Json;

/// `seq(a, b)`/`seq(a, b, s)`/`seq_len(n)` → `range` bornes
/// **incluses** ; `by=`/`length.out=` nommés (v0 : by seul).
pub fn seq_of(n: &str, a: Vec<Json>) -> Result<Json, String> {
    use super::pyexpr::{get, tag};
    let (mut pos, mut by) = (vec![], Json::Null);
    for x in a {
        if tag(&x) == "Pair" {
            if matches!(
                get(&x, "k").and_then(|k| get(k, "id")),
                Some(Json::Str(s)) if s == "by"
            ) {
                by = get(&x, "v").cloned().unwrap_or(Json::Null);
            }
            // `length.out`/`along.with`/`from`/`to` nommés → v0 :
            // only pos + by are honored.
            continue;
        }
        pos.push(x);
    }
    let one = || obj("Const", &[("v", jn(1.0))]);
    if n == "seq_len" {
        let [n2] = pos.as_slice() else {
            return Err(juv_rt::terr!("`seq_len(n)` expected", "`seq_len(n)` attendu"));
        };
        return Ok(call(name("range"),
            vec![one(), bin(n2.clone(), "Add", one())]));
    }
    let [lo, hi] = pos.as_slice() else {
        return Err(juv_rt::terr!("`seq(a, b[, by])` expected", "`seq(a, b[, by])` attendu"));
    };
    let mut args = vec![lo.clone(), bin(hi.clone(), "Add", one())];
    if !matches!(by, Json::Null) {
        args.push(by);
    }
    Ok(call(name("range"), args))
}

/// `is.<T>(x)` → `type(x) == "…"` ; `is.na`/`is.null` → `== none`.
/// `as.<T>` → Juv casts; unknown `as.*` → identity.
fn route_is(n: &str, a: Vec<Json>) -> Option<Json> {
    let t = match n.strip_prefix("is.")? {
        "na" | "null" | "missing" => {
            let [x] = &a[..] else { return Some(Json::Null) };
            return Some(cmp(x.clone(), "Eq",
                obj("Const", &[("v", Json::Null)])));
        }
        "numeric" | "double" => return Some(
            BoolOpOr::num_or(&a)),
        "integer" => "int",
        "character" | "string" => "str",
        "logical" => "bool",
        "list" | "vector" | "atomic" => "list",
        "data.frame" | "environment" => "dict",
        "function" => "fn",
        "empty" => return Some(cmp(call(name("len"), a),
            "Eq", obj("Const", &[("v", jn(0.0))]))),
        _ => return None,
    };
    let [x] = &a[..] else { return Some(Json::Null) };
    Some(cmp(call(name("type"), vec![x.clone()]), "Eq",
        obj("Const", &[("v", js(t))])))
}

struct BoolOpOr;
impl BoolOpOr {
    /// `is.numeric` → `type=="int" || type=="float"`.
    fn num_or(a: &[Json]) -> Json {
        let [x] = a else { return Json::Null };
        let eq = |t: &str| cmp(call(name("type"), vec![x.clone()]),
            "Eq", obj("Const", &[("v", js(t))]));
        obj("BoolOp", &[("op", js("Or")),
            ("vals", Json::Arr(vec![eq("int"), eq("float")]))])
    }
}

/// `as.<T>` → builtin de cast ; `as.list`/`as.vector` → `list`,
/// `as.data.frame`/unknown `as.*` → identity (v0).
fn route_as(n: &str, a: Vec<Json>) -> Option<Json> {
    let t = n.strip_prefix("as.")?;
    let b = match t {
        "numeric" | "double" => "float",
        "integer" => "int",
        "character" | "string" => "str",
        "logical" => "jnum",
        "list" | "vector" => "list",
        _ => return Some(call(name("list"), a)),
    };
    Some(call(name(b), a))
}

/// Table 1:1 ; préfixes `is.`/`as.` traités en amont.
pub fn route(n: &str) -> Option<&'static str> {
    Some(match n {
        "length" => "len", "str_length" | "nchar" => "len",
        "toupper" => "upper", "tolower" => "lower",
        "trimws" => "strip", "startsWith" => "startswith",
        "endsWith" => "endswith", "sub" | "gsub" => "replace",
        "grepl" => "jmatch", "strsplit" => "split",
        "abs" => "abs", "sqrt" => "sqrt", "floor" => "floor",
        "ceiling" => "ceil", "round" => "round", "sign" => "sign",
        "sum" => "sum", "min" => "min", "max" => "max",
        "which.min" => "index", "which.max" => "index",
        "Filter" => "filter", "Reduce" => "reduce",
        "Map" | "mapply" => "map",
        "stop" => "rpanic", "warning" | "message" => "eprint",
        "stopifnot" => "rassert", "print2" => "print",
        "Sys.time" => "now", "Sys.Date" => "clock",
        "Sys.sleep" => "sleep", "readline" => "input",
        "file.exists" => "exists", "readLines" => "read_lines",
        "writeLines" | "write" => "write_file",
        "readRDS" | "read.csv" => "read_file",
        "dim" => "n_shape", "t" => "n_shape",
        "as.character2" => "str",
        _ => return None,
    })
}

/// Point d'entrée `call_of` du bas de `rrpe4` (is./as. d'abord).
pub fn fallback(n: &str, a: Vec<Json>) -> Option<Json> {
    route_is(n, a.clone()).or_else(|| route_as(n, a.clone()))
        .or_else(|| route(n).map(|b| call(name(b), a)))
}
