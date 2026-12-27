//! Table `route` : appels Julia -> builtins Juv (extrait de `jlpe2`).

/// Appels Julia → builtins Juv (1:1) ; `x isa T` → type name.
pub(super) fn route(n: &str) -> Option<&'static str> {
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
