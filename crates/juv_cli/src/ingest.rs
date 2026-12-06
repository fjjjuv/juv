//! `juv ingest <f.py>` — X1 v0 : abaisse du code Python dans Juv.
//! `python -c` (`ast` → JSON via `pyast`) → source `.juv` à côté :
//! le code étranger devient du Juv natif — même lexer → même GSP →
//! même cristallisation C. `import` → commentaire + warn.

use juv_eval::json_parse::{from_json, Json};
use std::process::Command;

mod pat;
mod pyast;
mod pyexpr;
mod pyexpr2;
mod pyp;
mod pypat;
mod pypat2;
mod pypexpr;
mod pypexpr2;
mod pypexpr3;
mod pypexpr4;
mod pypexpr5;
mod pypstmt;
mod pypstmt2;
mod pypstmt3;
mod pypstmt4;
mod pytok;
mod pytoke;
mod pytokf;
mod pytoks;
mod stmt;
mod stmt_extra;

/// `juv ingest [--run] <f.py>` → `<f>.juv` (puis `run` si --run).
pub fn ingest(path: Option<&String>, run: bool) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .py manquant");
        return 2;
    };
    let j = match ast(path) {
        Ok(j) => j,
        Err(m) => {
            eprintln!("{m}");
            return 2;
        }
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

/// AST : parseur maison `pyp::file` d'abord (zéro dépendance) ;
/// en cas d'échec, secours `python -c pyast` si installé.
/// `JUV_INGEST_PY=1` force le chemin python (golden-diff).
fn ast(path: &str) -> Result<Json, String> {
    let py_path = |path: &str| {
        ast_py(path).and_then(|o| {
            from_json(&o).map_err(|_| "ingest : JSON invalide".into())
        })
    };
    if std::env::var_os("JUV_INGEST_PY").is_some() {
        return py_path(path);
    }
    let src = std::fs::read_to_string(path)
        .map_err(|_| format!("ingest : {path} illisible"))?;
    match pyp::file(&src) {
        Ok(j) => Ok(j),
        Err(em) => py_path(path)
            .map_err(|e2| format!("ingest : {em} ({e2})")),
    }
}

/// Secours historique : `python -c` (`ast` → JSON via `pyast`).
fn ast_py(path: &str) -> Result<String, String> {
    let exe = ["python", "python3"]
        .iter()
        .find(|e| Command::new(e).arg("--version").output().is_ok())
        .ok_or("`python`/`python3` introuvable")?;
    let o = Command::new(exe)
        .args(["-c", pyast::PYAST, path])
        .output()
        .map_err(|e| format!("spawn python ({e})"))?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr)
            .lines()
            .last()
            .unwrap_or("?")
            .to_string());
    }
    String::from_utf8(o.stdout).map_err(|_| "utf8".into())
}
