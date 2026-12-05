//! Builtins : `print`, `len`, `range`, `str`, `int`, `float`,
//! `type`, `push`, `abs`.

use crate::RtValue;

/// Noms des builtins, liés dans le scope global par juv_eval.
pub const BUILTINS: &[&str] = &[
    "print", "len", "range", "str", "int", "float", "type", "push", "pop", "abs",
    "sum", "min", "max", "reverse", "join", "upper", "lower",
    "split", "strip", "lstrip", "rstrip", "replace", "startswith", "endswith",
    "find", "count",
    "sorted", "enumerate", "zip",
    "keys", "values", "has", "get", "del", "items",
    "at", "input",
    "map", "filter", "reduce", "any", "all",
    "list", "isinstance", "getattr", "setattr", "hasattr",
    "read_file", "write_file", "append_file", "read_lines",
    "exists", "env_var", "sys_args", "eprint",
    "ord", "chr", "hex", "bin", "oct", "round", "floor", "ceil",
    "divmod", "sqrt", "sign",
    "index", "title", "zfill", "ljust", "rjust", "center",
    "isdigit", "isalpha", "isspace", "isalnum", "swapcase", "capitalize",
    "insert", "remove", "extend", "sort", "setdefault", "update",
    "now", "clock", "sleep",
    "set", "add", "discard", "union", "inter", "diff",
];

/// Exécute un builtin. Erreur = message (le caller ajoute la ligne).
pub fn call_builtin(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    if crate::agg::AGG_BUILTINS.contains(&name) {
        return crate::agg::call_agg(name, args);
    }
    if crate::strfns::STR_FNS.contains(&name) {
        return crate::strfns::call_strfn(name, args);
    }
    if crate::listfns::LIST_FNS.contains(&name) {
        return crate::listfns::call_listfn(name, args);
    }
    if crate::dictfns::DICT_FNS.contains(&name) {
        return crate::dictfns::call_dictfn(name, args);
    }
    if crate::iofns::IO_FNS.contains(&name) {
        return crate::iofns::call_io(name, args);
    }
    if crate::numfns::NUM_FNS.contains(&name) {
        return crate::numfns::call_num(name, args);
    }
    if crate::strfns2::STR2_FNS.contains(&name) {
        return crate::strfns2::call_str2(name, args);
    }
    if crate::collfns::COLL_FNS.contains(&name) {
        return crate::collfns::call_coll(name, args);
    }
    if crate::setfns::SET_FNS.contains(&name) {
        return crate::setfns::call_set(name, args);
    }
    match name {
        "print" => {
            let parts: Vec<String> = args.iter().map(|a| format!("{a}")).collect();
            println!("{}", parts.join(" "));
            Ok(RtValue::None)
        }
        "len" => match args {
            [RtValue::Str(s)] => Ok(RtValue::Int(s.chars().count() as i64)),
            [RtValue::List(l)] => Ok(RtValue::Int(l.lock().unwrap().len() as i64)),
            [RtValue::Dict(d)] => Ok(RtValue::Int(d.lock().unwrap().len() as i64)),
            [RtValue::Set(s)] => Ok(RtValue::Int(s.lock().unwrap().len() as i64)),
            [v] => Err(format!("len({}) invalide", v.type_name())),
            _ => Err(format!("len attend 1 arg, reçu {}", args.len())),
        },
        "range" => range(args),
        "str" => match args {
            [v] => Ok(RtValue::Str(format!("{v}"))),
            _ => Err("str attend 1 arg".into()),
        },
        "int" => match args {
            [RtValue::Int(v)] => Ok(RtValue::Int(*v)),
            [RtValue::Float(v)] => Ok(RtValue::Int(*v as i64)),
            [RtValue::Str(s)] => s
                .trim()
                .parse()
                .map(RtValue::Int)
                .map_err(|_| format!("int('{s}') invalide")),
            [RtValue::Bool(b)] => Ok(RtValue::Int(*b as i64)),
            [v] => Err(format!("int({}) invalide", v.type_name())),
            _ => Err("int attend 1 arg".into()),
        },
        "float" => match args {
            [RtValue::Float(v)] => Ok(RtValue::Float(*v)),
            [RtValue::Int(v)] => Ok(RtValue::Float(*v as f64)),
            [RtValue::Str(s)] => s
                .trim()
                .parse()
                .map(RtValue::Float)
                .map_err(|_| format!("float('{s}') invalide")),
            [v] => Err(format!("float({}) invalide", v.type_name())),
            _ => Err("float attend 1 arg".into()),
        },
        "type" => match args {
            [v] => Ok(RtValue::Str(v.type_name().to_string())),
            _ => Err("type attend 1 arg".into()),
        },
        "push" => match args {
            [RtValue::List(l), v] => {
                l.lock().unwrap().push(v.clone());
                Ok(RtValue::None)
            }
            _ => Err("push attend (list, valeur)".into()),
        },
        "pop" => match args {
            [RtValue::List(l)] => Ok(l.lock().unwrap().pop().unwrap_or(RtValue::None)),
            _ => Err("pop attend (list)".into()),
        },
        "abs" => match args {
            [RtValue::Int(v)] => Ok(RtValue::Int(v.abs())),
            [RtValue::Float(v)] => Ok(RtValue::Float(v.abs())),
            [v] => Err(format!("abs({}) invalide", v.type_name())),
            _ => Err("abs attend 1 arg".into()),
        },
        // `at(c, i)` — indexation sûre : `none` au lieu d'une erreur
        // si hors limites / clé absente.
        "at" => match args {
            [RtValue::List(l), RtValue::Int(i)] => {
                let items = l.lock().unwrap();
                let n = items.len() as i64;
                let j = if *i < 0 { i + n } else { *i };
                if j < 0 || j >= n {
                    Ok(RtValue::None)
                } else {
                    Ok(items[j as usize].clone())
                }
            }
            [RtValue::Str(s), RtValue::Int(i)] => {
                let n = s.chars().count() as i64;
                let j = if *i < 0 { i + n } else { *i };
                if j < 0 || j >= n {
                    Ok(RtValue::None)
                } else {
                    Ok(RtValue::Str(
                        s.chars().nth(j as usize).unwrap().to_string(),
                    ))
                }
            }
            [RtValue::Dict(d), k] => match crate::RtKey::of(k) {
                Ok(rk) => Ok(d.lock().unwrap().get(&rk).cloned().unwrap_or(RtValue::None)),
                Err(_) => Ok(RtValue::None),
            },
            _ => Err("at attend (conteneur, index)".into()),
        },
        "input" => {
            if let [RtValue::Str(prompt)] = args {
                print!("{prompt}");
                use std::io::Write;
                let _ = std::io::stdout().flush();
            } else if !args.is_empty() {
                return Err("input attend 0-1 arg (prompt)".into());
            }
            let mut line = String::new();
            match std::io::stdin().read_line(&mut line) {
                Ok(_) => Ok(RtValue::Str(line.trim_end().to_string())),
                Err(e) => Err(format!("input: {e}")),
            }
        }
        // `list(x)` — conversion : str→chars, dict→clés, list→copie
        "list" => match args {
            [RtValue::List(l)] => Ok(RtValue::list(l.lock().unwrap().clone())),
            [RtValue::Str(s)] => Ok(RtValue::list(
                s.chars().map(|c| RtValue::Str(c.to_string())).collect(),
            )),
            [RtValue::Dict(d)] => Ok(RtValue::list(
                d.lock().unwrap().keys().map(|k| k.to_value()).collect(),
            )),
            [RtValue::Set(s)] => Ok(RtValue::list(
                s.lock().unwrap().iter().map(|k| k.to_value()).collect(),
            )),
            [v] => Err(format!("list({}) invalide", v.type_name())),
            _ => Err("list attend 1 arg".into()),
        },
        _ => Err(format!("builtin inconnu '{name}'")),
    }
}

/// range(stop) | range(start, stop) | range(start, stop, step)
fn range(args: &[RtValue]) -> Result<RtValue, String> {
    let to_i = |v: &RtValue| match v {
        RtValue::Int(i) => Ok(*i),
        _ => Err("range attend des int".to_string()),
    };
    let (start, stop, step) = match args {
        [a] => (0, to_i(a)?, 1),
        [a, b] => (to_i(a)?, to_i(b)?, 1),
        [a, b, c] => (to_i(a)?, to_i(b)?, to_i(c)?),
        _ => return Err(format!("range attend 1-3 args, reçu {}", args.len())),
    };
    if step == 0 {
        return Err("range: step nul".into());
    }
    let mut out = Vec::new();
    let mut i = start;
    while if step > 0 { i < stop } else { i > stop } {
        out.push(RtValue::Int(i));
        i += step;
    }
    Ok(RtValue::list(out))
}
