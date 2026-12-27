//! Core builtins: print/len/range/str/int/float/type/push/pop/abs/at/input/list.

use crate::RtValue;

pub const CORE_FNS: &[&str] = &[
    "print", "len", "range", "str", "int", "float", "type", "push",
    "pop", "abs", "at", "input", "list", "jstype", "jnum",
    "jparse", "jstr", "jint", "jpint", "jradix", "jfixed",
    "jrep1", "jshift", "junshift", "jsplice", "jfill", "jlindex", "jmath", "jrequire_err",
    "jrest", "jtype", "jseq", "jre_new", "jre_test",
    "jre_exec", "jre_all", "jmatch", "jmatchall", "jsearch",
    "jgen", "jnext", "jvalues",
    "jsym", "jsym_for", "jsym_key",
    "lget", "lset", "cprintf", "cformat",
    "rprintln", "rprint", "reprintln", "reprint", "rformat", "jfmt",
    "rassert", "rpanic", "rdbg", "runwrap", "rerr", "risok", "riserr",
    "rremove", "rinsert", "rclear", "rparse",
    "jreplace", "jreplaceall", "jsplit",
];

pub fn call_core(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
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
            [v] => Err(crate::terr!("len({}) invalid", "len({}) invalide", v.type_name())),
            _ => Err(crate::terr!("len expects 1 arg, got {}", "len attend 1 arg, reçu {}", args.len())),
        },
        "range" => range(args),
        "str" => match args { [v] => Ok(RtValue::Str(format!("{v}"))), _ => Err(crate::terr!("str expects 1 arg", "str attend 1 arg")) },
        "int" => match args {
            [RtValue::Int(v)] => Ok(RtValue::Int(*v)),
            [RtValue::Float(v)] => Ok(RtValue::Int(*v as i64)),
            [RtValue::Bool(b)] => Ok(RtValue::Int(*b as i64)),
            [RtValue::Str(s)] => s.trim().parse().map(RtValue::Int)
                .map_err(|_| crate::terr!("int('{s}') invalid", "int('{s}') invalide")),
            [v] => Err(crate::terr!("int({}) invalid", "int({}) invalide", v.type_name())),
            _ => Err(crate::terr!("int expects 1 arg", "int attend 1 arg")),
        },
        "float" => match args {
            [RtValue::Float(v)] => Ok(RtValue::Float(*v)),
            [RtValue::Int(v)] => Ok(RtValue::Float(*v as f64)),
            [RtValue::Str(s)] => s.trim().parse().map(RtValue::Float)
                .map_err(|_| crate::terr!("float('{s}') invalid", "float('{s}') invalide")),
            [v] => Err(crate::terr!("float({}) invalid", "float({}) invalide", v.type_name())),
            _ => Err(crate::terr!("float expects 1 arg", "float attend 1 arg")),
        },
        "type" => match args { [v] => Ok(RtValue::Str(v.type_name().into())), _ => Err(crate::terr!("type expects 1 arg", "type attend 1 arg")) },
        "jfmt" => crate::rfn::call("jfmt", args),
        "jparse" => crate::jsonfns::jparse(args), "jstr" => crate::jstrfns::jstr(args),
        n if n.starts_with('j') => crate::jsfns::call_js(n, args),
        n @ ("lget" | "lset") => crate::lfn::call(n, args),
        n @ ("cprintf" | "cformat") => crate::cfn::call(n, args),
        n @ ("rprintln" | "rprint" | "reprintln" | "reprint" | "rformat"
            | "rassert" | "rpanic" | "rdbg" | "runwrap" | "rerr" | "risok"
            | "riserr" | "rremove" | "rinsert" | "rclear" | "rparse") =>
            crate::rfn::call(n, args),
        "push" => match args {
            [RtValue::List(l), v] => {
                l.lock().unwrap().push(v.clone());
                Ok(RtValue::None)
            }
            _ => Err(crate::terr!("push expects (list, value)", "push attend (list, valeur)")),
        },
        "pop" => match args {
            [RtValue::List(l)] => {
                Ok(l.lock().unwrap().pop().unwrap_or(RtValue::None))
            }
            _ => Err(crate::terr!("pop expects (list)", "pop attend (list)")),
        },
        "abs" => match args {
            [RtValue::Int(v)] => Ok(RtValue::Int(v.abs())),
            [RtValue::Float(v)] => Ok(RtValue::Float(v.abs())),
            [v] => Err(crate::terr!("abs({}) invalid", "abs({}) invalide", v.type_name())),
            _ => Err(crate::terr!("abs expects 1 arg", "abs attend 1 arg")),
        },
        // `at(c, i)` — safe indexing: `none` if out of bounds / absent.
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
                match s.chars().nth(j as usize).filter(|_| j >= 0 && j < n) {
                    Some(c) => Ok(RtValue::Str(c.to_string())),
                    None => Ok(RtValue::None),
                }
            }
            [RtValue::Dict(d), k] => match crate::RtKey::of(k) {
                Ok(rk) => Ok(d.lock().unwrap().get(&rk).cloned().unwrap_or(RtValue::None)),
                Err(_) => Ok(RtValue::None),
            },
            _ => Err(crate::terr!("at expects (container, index)", "at attend (conteneur, index)")),
        },
        "input" => {
            if let [RtValue::Str(prompt)] = args {
                print!("{prompt}");
                use std::io::Write;
                let _ = std::io::stdout().flush();
            } else if !args.is_empty() {
                return Err(crate::terr!("input expects 0-1 arg (prompt)", "input attend 0-1 arg (prompt)"));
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
            [v] => Err(crate::terr!("list({}) invalid", "list({}) invalide", v.type_name())),
            _ => Err(crate::terr!("list expects 1 arg", "list attend 1 arg")),
        },
        _ => Err(crate::terr!("unknown core '{name}'", "core inconnu '{name}'")),
    }
}

/// range(stop) | range(start, stop) | range(start, stop, step)
fn range(args: &[RtValue]) -> Result<RtValue, String> {
    let to_i = |v: &RtValue| match v {
        RtValue::Int(i) => Ok(*i),
        _ => Err(crate::terr!("range expects ints", "range attend des int")),
    };
    let (start, stop, step) = match args {
        [a] => (0, to_i(a)?, 1),
        [a, b] => (to_i(a)?, to_i(b)?, 1),
        [a, b, c] => (to_i(a)?, to_i(b)?, to_i(c)?),
        _ => return Err(crate::terr!("range expects 1-3 args, got {}", "range attend 1-3 args, reçu {}", args.len())),
    };
    if step == 0 {
        return Err(crate::terr!("range: zero step", "range: step nul"));
    }
    let mut out = Vec::new();
    let mut i = start;
    while if step > 0 { i < stop } else { i > stop } {
        out.push(RtValue::Int(i));
        i += step;
    }
    Ok(RtValue::list(out))
}
