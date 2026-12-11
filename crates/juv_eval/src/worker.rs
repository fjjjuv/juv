//! Persistent worker engine (M7), shared by `pyworker` and
//! `jsworker`: one living process, JSON-lines protocol —
//!   `{"m":mod,"f":fn,"a":[..]}`  → `mod.fn(*a)` call
//!   `{"h":id,"f":m,"a":[..]}`    → méthode d'objet distant
//! Réponses `{"ok":true,"r":v}` / `{"ok":true,"h":id}` (résultat non
//! sérialisable → handle `fobj`) / `{"ok":false,"e":msg}`.
//! Mutex (one pipe), lazy spawn, respawn + retry if dead.

use crate::error::EvalError;
use crate::json_parse::{from_json, Json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, MutexGuard, OnceLock};

pub struct Worker {
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    child: Child,
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

impl Worker {
    /// Launches `cmd` with piped stdin/stdout, inherited stderr.
    pub fn spawn(mut cmd: Command) -> Result<Self, EvalError> {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| EvalError::new(format!("worker : spawn ({e})"), 0))?;
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Ok(Worker { stdin, stdout, child })
    }
}

/// `OnceLock<Mutex<Option<Worker>>>` initialized empty.
pub fn slot(
    s: &'static OnceLock<Mutex<Option<Worker>>>,
) -> MutexGuard<'static, Option<Worker>> {
    s.get_or_init(|| Mutex::new(None)).lock().unwrap()
}

/// Request → response (one line each way). `Err` = dead worker.
fn ask(w: &mut Worker, req: &str) -> Result<String, ()> {
    w.stdin
        .write_all(req.as_bytes())
        .and_then(|_| w.stdin.write_all(b"\n"))
        .and_then(|_| w.stdin.flush())
        .map_err(|_| ())?;
    let mut s = String::new();
    match w.stdout.read_line(&mut s) {
        Ok(0) | Err(_) => Err(()),
        Ok(_) => Ok(s.trim().to_string()),
    }
}

/// Send; dead worker → Drop, respawn, a single retry.
/// `kind` tags the dict-handle (`"py"`/`"js"`); `label` names the
/// bridge in errors (`"python"`/`"node"`).
pub fn roundtrip(
    s: &'static OnceLock<Mutex<Option<Worker>>>,
    spawn: impl Fn() -> Result<Worker, EvalError>,
    req: &str,
    name: &str,
    kind: &str,
    label: &str,
    line: u32,
) -> Result<Json, EvalError> {
    let mut g = slot(s);
    for _ in 0..2 {
        if g.is_none() {
            *g = Some(spawn()?);
        }
        if let Ok(txt) = ask(g.as_mut().unwrap(), req) {
            return parse_resp(&txt, name, kind, label, line);
        }
        *g = None;
    }
    Err(EvalError::new(
        format!("{name} : worker {label} injoignable"),
        line,
    ))
}

/// Serializes args to JSON for the `"a"` field.
pub fn args_json(
    a: &[crate::value::Value],
    name: &str,
    line: u32,
) -> Result<String, EvalError> {
    crate::json::to_json(&crate::value::Value::list(a.to_vec()))
        .map_err(|m| EvalError::new(format!("{name} : {m}"), line))
}

/// `,"k":{...}` ou `""` — kwargs distants (Python `**kwargs` ;
/// on the Node side the last arg receives the object).
pub fn kw_json(
    named: &[(String, crate::value::Value)],
    name: &str,
    line: u32,
) -> Result<String, EvalError> {
    if named.is_empty() {
        return Ok(String::new());
    }
    let d = crate::value::Value::dict(
        named
            .iter()
            .map(|(k, v)| (juv_rt::RtKey::Str(k.clone()), v.clone()))
            .collect(),
    );
    Ok(format!(
        ",\"k\":{}",
        crate::json::to_json(&d)
            .map_err(|m| EvalError::new(format!("{name} : {m}"), line))?
    ))
}

/// `"r"` → Json ; `"h":id` → dict-handle `__fobj/__foid`.
fn parse_resp(
    txt: &str,
    name: &str,
    kind: &str,
    label: &str,
    line: u32,
) -> Result<Json, EvalError> {
    let j = from_json(txt)
        .map_err(|m| EvalError::new(juv_rt::terr!("{name}: invalid response ({m})", "{name} : réponse invalide ({m})"), line))?;
    let Json::Obj(o) = j else {
        return Err(EvalError::new(juv_rt::terr!("{name}: non-object response", "{name} : réponse non-objet"), line));
    };
    match (o.get("ok"), o.get("h")) {
        (Some(Json::Bool(true)), Some(Json::Num(h))) => {
            Ok(crate::fobj::marker(kind, *h as i64))
        }
        (Some(Json::Bool(true)), _) => Ok(o.get("r").cloned().unwrap_or(Json::Null)),
        _ => {
            let e = match o.get("e") {
                Some(Json::Str(s)) => s.clone(),
                _ => juv_rt::terr!("unknown error", "erreur inconnue"),
            };
            Err(EvalError::new(format!("foreign {label} {name} : {e}"), line))
        }
    }
}
