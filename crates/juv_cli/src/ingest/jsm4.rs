//! Map/Set JS + receveurs-espaces (`named` : `console`/`Math`/
//! `Object`/`Date`/`JSON`/`Array`). `m.set`/`get`/`has`/`size`
//! may also be class methods: each desugar is **guarded by
//! `type(recv)`** (dict/set → builtin, else ordinary
//! attribute call).

use super::jsj::{bin, cmp, js, obj};
use super::jsm::{is_name, ncall, one};
use juv_eval::json_parse::Json;

pub use super::jsm4b::{dual, mset, sizep};

/// Named receivers — `None` if `recv` isn't one
/// (→ repli `jsm2::inst`, méthode d'instance ordinaire).
pub fn named(recv: &Json, m: &str, a: &[Json]) -> Result<Option<Json>, String> {
    let v = || a.to_vec();
    Ok(match () {
        _ if is_name(recv, "console") => match m {
            "log" | "info" | "debug" => ncall("print", v()),
            "warn" | "error" => ncall("eprint", v()),
            _ => return Err(format!("console.{m} v0")),
        },
        // `jint`: single JS `number` — int if integral (4 not 4.0).
        _ if is_name(recv, "Math") => {
            let ji = |f: &str| ncall("jint", vec![ncall(f, v())]);
            match m {
                "floor" => ji("floor"), "ceil" => ji("ceil"),
                "sqrt" => ji("sqrt"), "round" => ji("round"),
                "abs" => ncall("abs", v()), "trunc" => ncall("int", v()),
                "max" => ncall("max", v()), "min" => ncall("min", v()),
                "sign" => ncall("sign", v()),
                "pow" => bin(a[0].clone(), "Pow", a[1].clone()),
                // Transcendantaux + random → `jint(jmath(op,…))`.
                m2 @ ("log" | "log2" | "log10" | "exp" | "sin" | "cos" | "tan"
                    | "asin" | "acos" | "atan" | "atan2" | "cbrt" | "hypot"
                    | "expm1" | "log1p" | "random") => ncall("jint",
                    vec![ncall("jmath",
                    super::jsm::args2(obj("Const", &[("v", js(m2))]), a))]),
                _ => return Err(format!("Math.{m} v0")),
            }
        }
        _ if is_name(recv, "Object") => match m {
            "keys" => ncall("keys", v()), "values" => ncall("values", v()),
            "entries" => ncall("items", v()),
            "fromEntries" => super::jsm3::dcomp(one(a, m)?),
            "hasOwn" => cmp(one(&a[1..], m)?, "In", one(a, m)?),
            "assign" => oassign(a)?,
            // `freeze`/`seal` — no immutability in Juv: identity
            // bridge (the next mutation stays silent).
            "freeze" | "seal" => one(a, m)?,
            _ => return Err(format!("Object.{m} v0")),
        },
        _ if is_name(recv, "Symbol") => ncall(match m {
            "for" => "jsym_for", "keyFor" => "jsym_key",
            _ => return Err(format!("Symbol.{m} v0")),
        }, v()),
        _ if is_name(recv, "Date") && m == "now" => ncall("now", v()),
        _ if is_name(recv, "Array") => return super::jsm3::array(m, v()).map(Some),
        // Juv `str` doesn't produce JSON (spaces/quotes) → builtins.
        _ if is_name(recv, "JSON") => match m {
            "parse" | "stringify" => ncall(
                if m == "parse" { "jparse" } else { "jstr" }, v()),
            _ => return Err(format!("JSON.{m} v0")),
        },
        // Noyaux Node (`import fs from 'fs'` → receveur `fs`).
        _ if is_name(recv, "fs") => match m {
            "readFileSync" => ncall("read_file", v()),
            "writeFileSync" => ncall("write_file", v()),
            "appendFileSync" => ncall("append_file", v()),
            "existsSync" => ncall("exists", v()),
            "readdirSync" => ncall("ls", v()),
            "mkdirSync" => ncall("mkdir", v()),
            "unlinkSync" | "rmSync" => ncall("rm", v()),
            "renameSync" => ncall("mv", v()),
            "copyFileSync" => ncall("cp", v()),
            _ => return Err(format!("fs.{m} v0")),
        },
        _ if is_name(recv, "path") => match m {
            "join" => ncall("join_path", v()),
            "basename" => ncall("basename", v()),
            "dirname" => ncall("dirname", v()),
            "extname" => ncall("extname", v()),
            _ => return Err(format!("path.{m} v0")),
        },
        _ => return Ok(None),
    })
    .map(Some)
}

/// `Object.assign(t, s…)` — JS rend t : `(t if update(t, dmerge(s…)) is none else t)`.
fn oassign(a: &[Json]) -> Result<Json, String> {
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


