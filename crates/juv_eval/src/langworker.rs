//! Ponts runtimes managés génériques (T3) — même protocole
//! lignes-JSON que `pyworker`/`jsworker`, script par langage.
//! v0 : `ruby` (Object.const_get(m).send(f,*a)) et `php`
//! (call_user_func([m,f],...a) — classe ou fonction si m="").
//! Lua = non fait (pas de JSON stdlib — exigerait un parseur maison).

use crate::error::EvalError;
use crate::json::json_str;
use crate::json_parse::Json;
use crate::value::Value;
use crate::worker::{args_json, kw_json, roundtrip, Worker};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

static RB: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
static PHP: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
static JV: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
static CS: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();


/// Slot worker par langage (`&'static` — un process persistant
/// par lang, respawn paresseux via `roundtrip`).
fn wfor(lang: &str) -> &'static OnceLock<Mutex<Option<Worker>>> {
    match lang {
        "java" => &JV,
        "dotnet" => &CS,
        "php" => &PHP,
        _ => &RB,
    }
}

pub(crate) fn exe(names: &[&str]) -> Option<String> {
    for n in names {
        if Command::new(n).arg("--version").output().is_ok()
            || Command::new(n).arg("-v").output().is_ok()
        {
            return Some(n.to_string());
        }
    }
    None
}

fn spawn(lang: &str) -> Result<Worker, EvalError> {
    if lang == "java" {
        return crate::langw_jvm::spawn_java();
    }
    if lang == "dotnet" {
        return crate::langw_net::spawn_net();
    }
    let (names, arg, script) = match lang {
        "ruby" => (
            vec!["ruby"],
            "-e",
            crate::langw_scripts::RBSCRIPT,
        ),
        _ => (vec!["php", "php.exe"], "-r", crate::langw_scripts::PHPSCRIPT),
    };
    let x = exe(&names).ok_or_else(|| {
        EvalError::new(format!("foreign {lang} : runtime introuvable"), 0)
    })?;
    Worker::spawn({
        let mut c = Command::new(x);
        c.args([arg, script]);
        c
    })
}

/// `m.f(a, named)` → `Json` brut — `lang` = "ruby" | "php".
pub fn call(
    lang: &str,
    m: &str,
    f: &str,
    a: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"m\":{},\"f\":{},\"a\":{}{}}}",
        json_str(m),
        json_str(f),
        args_json(a, f, line)?,
        kw_json(named, f, line)?
    );
    let w = wfor(lang);
    roundtrip(w, || spawn(lang), &r, f, lang, lang, line)
}

/// `O[id].name` — propriété sur objet distant.
pub fn get_prop(
    lang: &str,
    id: i64,
    name: &str,
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!("{{\"h\":{id},\"g\":{}}}", json_str(name));
    let w = wfor(lang);
    roundtrip(w, || spawn(lang), &r, name, lang, lang, line)
}

/// `O[id].name(args)` — méthode sur objet distant.
pub fn call_method(
    lang: &str,
    id: i64,
    name: &str,
    a: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"h\":{id},\"f\":{},\"a\":{}{}}}",
        json_str(name),
        args_json(a, name, line)?,
        kw_json(named, name, line)?
    );
    let w = wfor(lang);
    roundtrip(w, || spawn(lang), &r, name, lang, lang, line)
}
