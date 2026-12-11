//! Pont JVM (T3) — worker `java` en mode source unique
//! (`java JuvWorker.java`, JDK ≥11), protocole lignes-JSON
//! identical to `pyworker`/`jsworker`: `{"m":cls,"f":m,"a":[..]}`,
//! handles `h`, `g` = field/getter, `__getitem__/__setitem__` on
//! List/Map/tableau. Classe `m` = FQN (`java.lang.Math`) ou classe
//! compiled in the cwd (`-cp .` + `JUV_JAVA_CP`).

use crate::error::EvalError;
use crate::worker::Worker;
use std::process::Command;

/// Writes the worker into `%TEMP%/juv/` (once — content compared)
/// then launches it in source mode: no `javac` required.
pub fn spawn_java() -> Result<Worker, EvalError> {
    crate::langworker::exe(&["java"]).ok_or_else(|| {
        EvalError::new(juv_rt::terr!("foreign java: runtime not found", "foreign java : runtime introuvable"), 0)
    })?;
    let dir = std::env::temp_dir().join("juv_worker");
    std::fs::create_dir_all(&dir)
        .map_err(|e| EvalError::new(format!("worker java : {e}"), 0))?;
    let src = dir.join("JuvWorker.java");
    let stale = match std::fs::read_to_string(&src) {
        Ok(s) => s != crate::jvsrc::JVSCRIPT,
        Err(_) => true,
    };
    if stale {
        std::fs::write(&src, crate::jvsrc::JVSCRIPT)
            .map_err(|e| EvalError::new(format!("worker java : {e}"), 0))?;
    }
    // `-cp .`: `Class.forName("MonClass")` resolves the user's
    // classes from the cwd; `JUV_JAVA_CP` adds directories.
    let mut cp = String::from(".");
    if let Ok(extra) = std::env::var("JUV_JAVA_CP") {
        if !extra.is_empty() {
            cp = format!("{extra}{}{cp}", std::path::MAIN_SEPARATOR);
        }
    }
    Worker::spawn({
        let mut c = Command::new("java");
        c.args(["-cp", &cp]).arg(&src);
        c
    })
}

