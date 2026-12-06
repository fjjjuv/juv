//! Pont JVM (T3) — worker `java` en mode source unique
//! (`java JuvWorker.java`, JDK ≥11), protocole lignes-JSON
//! identique à `pyworker`/`jsworker` : `{"m":cls,"f":m,"a":[..]}`,
//! handles `h`, `g` = champ/getter, `__getitem__/__setitem__` sur
//! List/Map/tableau. Classe `m` = FQN (`java.lang.Math`) ou classe
//! utilisateur compilée dans le cwd (`-cp .` + `JUV_JAVA_CP`).

use crate::error::EvalError;
use crate::worker::Worker;
use std::process::Command;

/// Écrit le worker dans `%TEMP%/juv/` (une fois — contenu comparé)
/// puis le lance en mode source : pas de `javac` exigé.
pub fn spawn_java() -> Result<Worker, EvalError> {
    crate::langworker::exe(&["java"]).ok_or_else(|| {
        EvalError::new("foreign java : runtime introuvable", 0)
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
    // `-cp .` : `Class.forName("MonClass")` résout les classes
    // utilisateur du cwd ; `JUV_JAVA_CP` ajoute des répertoires.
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

