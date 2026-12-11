//! .NET bridge (T3) — C# worker compiled ONCE by `csc.exe`
//! (.NET Framework present on Windows) into `%TEMP%/juv/`,
//! protocole lignes-JSON identique aux autres workers :
//! `{"m":"System.Math","f":"Sqrt","a":[..]}` → réflexion ;
//! `Type.GetType` then scan of the cwd's `*.dll` for classes
//! utilisateur (`csc -target:library`). Handles `h`, `g` =
//! field/property/getter, `__getitem__/__setitem__` on
//! IList/IDictionary/tableaux.

use crate::error::EvalError;
use crate::worker::Worker;
use std::process::Command;

/// candidate csc: PATH then .NET 4.x frameworks on Windows.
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
        EvalError::new(juv_rt::terr!("foreign dotnet: runtime not found", "foreign dotnet : runtime introuvable"), 0)
    })?;
    let dir = std::env::temp_dir().join("juv_worker");
    std::fs::create_dir_all(&dir)
        .map_err(|e| EvalError::new(format!("worker dotnet : {e}"), 0))?;
    let src = dir.join("JuvWorker.cs");
    let exe = dir.join("JuvWorker.exe");
    // (Re)compiles only if the source changed or the exe is missing.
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

