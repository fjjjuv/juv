//! Pont .NET (T3) — worker C# compilé UNE fois par `csc.exe`
//! (.NET Framework présent sous Windows) dans `%TEMP%/juv/`,
//! protocole lignes-JSON identique aux autres workers :
//! `{"m":"System.Math","f":"Sqrt","a":[..]}` → réflexion ;
//! `Type.GetType` puis scan des `*.dll` du cwd pour les classes
//! utilisateur (`csc -target:library`). Handles `h`, `g` =
//! champ/propriété/getter, `__getitem__/__setitem__` sur
//! IList/IDictionary/tableaux.

use crate::error::EvalError;
use crate::worker::Worker;
use std::process::Command;

/// csc candidats : PATH puis frameworks .NET 4.x sous Windows.
fn csc() -> Option<String> {
    if let Some(x) = crate::langworker::exe(&["csc", "csc.exe"]) {
        return Some(x);
    }
    for v in ["v4.0.30319", "v3.5"] {
        for f in ["Framework64", "Framework"] {
            let p = format!(
                "C:\\Windows\\Microsoft.NET\\{f}\\{v}\\csc.exe"
            );
            if std::path::Path::new(&p).exists() {
                return Some(p);
            }
        }
    }
    None
}

pub fn spawn_net() -> Result<Worker, EvalError> {
    let c = csc().ok_or_else(|| {
        EvalError::new("foreign dotnet : runtime introuvable", 0)
    })?;
    let dir = std::env::temp_dir().join("juv_worker");
    std::fs::create_dir_all(&dir)
        .map_err(|e| EvalError::new(format!("worker dotnet : {e}"), 0))?;
    let src = dir.join("JuvWorker.cs");
    let exe = dir.join("JuvWorker.exe");
    // (Re)compile seulement si le source a changé ou l'exe manque.
    let stale = !exe.exists()
        || std::fs::read_to_string(&src).map(|s| s != crate::cssrc::CSSCRIPT).unwrap_or(true);
    if stale {
        std::fs::write(&src, crate::cssrc::CSSCRIPT)
            .map_err(|e| EvalError::new(format!("worker dotnet : {e}"), 0))?;
        let o = Command::new(&c)
            .args(["-nologo", &format!("-out:{}", exe.display())])
            .arg(&src)
            .output()
            .map_err(|e| EvalError::new(format!("csc : {e}"), 0))?;
        if !o.status.success() {
            return Err(EvalError::new(
                format!(
                    "csc : {}{}",
                    String::from_utf8_lossy(&o.stderr),
                    String::from_utf8_lossy(&o.stdout)
                ),
                0,
            ));
        }
    }
    Worker::spawn(Command::new(exe))
}

