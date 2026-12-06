//! `juv ingest <f.py>` — X1 v0 : abaisse du code Python dans Juv.
//! `python -c` (`ast` → JSON via `pyast`) → source `.juv` à côté :
//! le code étranger devient du Juv natif — même lexer → même GSP →
//! même cristallisation C. `import` → commentaire + warn.

use juv_eval::json_parse::from_json;
use std::process::Command;

mod pat;
mod pyast;
mod pyexpr;
mod pyexpr2;
mod stmt;
mod stmt_extra;

/// `juv ingest [--run] <f.py>` → `<f>.juv` (puis `run` si --run).
pub fn ingest(path: Option<&String>, run: bool) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .py manquant");
        return 2;
    };
    let src = match ast_json(path) {
        Ok(s) => s,
        Err(m) => {
            eprintln!("{m}");
            return 2;
        }
    };
    let Ok(j) = from_json(&src) else {
        eprintln!("ingest : JSON invalide");
        return 2;
    };
    let mut out = vec![format!("# ingesté depuis {path} (X1 v0)")];
    if let Err(e) = stmt::stmts(&j, 0, &mut out) {
        eprintln!("ingest : {e}");
        return 2;
    }
    let jp = path.replace(".py", "") + ".juv";
    if std::fs::write(&jp, out.join("\n") + "\n").is_err() {
        eprintln!("ingest : écriture de {jp} impossible");
        return 2;
    }
    println!("{jp}");
    if run { crate::cmd::run(&[jp]) } else { 0 }
}

fn ast_json(path: &str) -> Result<String, String> {
    let exe = ["python", "python3"]
        .iter()
        .find(|e| Command::new(e).arg("--version").output().is_ok())
        .ok_or("ingest : `python`/`python3` introuvable")?;
    let o = Command::new(exe)
        .args(["-c", pyast::PYAST, path])
        .output()
        .map_err(|e| format!("ingest : spawn python ({e})"))?;
    if !o.status.success() {
        return Err(format!(
            "ingest : {}",
            String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("?")
        ));
    }
    String::from_utf8(o.stdout).map_err(|_| "ingest : utf8".into())
}
