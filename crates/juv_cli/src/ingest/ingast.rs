//! Entrées AST par langue pour `juv ingest` : chaque parseur
//! maison produit le même arbre Json (shape Python-AST).

use juv_eval::json_parse::{from_json, Json};
use std::process::Command;
use super::{cc, elp, jlp, jsp, lp, pyast, pyp, rc, rrp};

/// AST : parseur maison `pyp::file` d'abord (zéro dépendance) ;
/// on failure, `python -c pyast` fallback if installed.
/// `JUV_INGEST_PY=1` forces the python path (golden-diff).
pub(super) fn ast(path: &str) -> Result<Json, String> {
    let py_path = |path: &str| {
        ast_py(path).and_then(|o| {
            from_json(&o).map_err(|_| juv_rt::terr!("ingest: invalid JSON", "ingest : JSON invalide"))
        })
    };
    if std::env::var_os("JUV_INGEST_PY").is_some() {
        return py_path(path);
    }
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    match pyp::file(&src) {
        Ok(j) => Ok(j),
        Err(em) => py_path(path)
            .map_err(|e2| format!("ingest : {em} ({e2})")),
    }
}

/// `.c`/`.h`: C parser v0 `cc::file` — same Json AST shape.
pub(super) fn ast_c(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    cc::file(&src)
}

/// `.js`: house parser `jsp::file` — same Python-AST Json shape
/// → same `stmt::stmts` emitter. Zero deps (no node).
pub(super) fn ast_rs(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    rc::file(&src)
}

pub(super) fn ast_lua(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    lp::file(&src)
}

/// `.jl`: Julia parser v0 `jlp::file` (T3) — same Json shape.
pub(super) fn ast_jl(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    jlp::file(&src)
}

/// `.r`/`.R` : parseur R v0 `rrp::file` (T3).
pub(super) fn ast_r(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    let j = rrp::file(&src)?;
    if std::env::var("JUV_AST").is_ok() {
        eprintln!("{j:?}");
    }
    Ok(j)
}

/// `.ex`/`.exs` : parseur Elixir v0 `elp::file` (T3-BEAM).
pub(super) fn ast_ex(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    let j = elp::file(&src)?;
    if std::env::var("JUV_AST").is_ok() {
        eprintln!("{j:?}");
    }
    Ok(j)
}

pub(super) fn ast_js(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    let dir = std::path::Path::new(path).parent()
        .unwrap_or(std::path::Path::new("."));
    jsp::file(&src, dir)
}

/// Secours historique : `python -c` (`ast` → JSON via `pyast`).
fn ast_py(path: &str) -> Result<String, String> {
    let exe = ["python", "python3"]
        .iter()
        .find(|e| Command::new(e).arg("--version").output().is_ok())
        .ok_or(juv_rt::terr!("`python`/`python3` not found", "`python`/`python3` introuvable"))?;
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
