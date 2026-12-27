//! `juv ingest <f.py>` — X1 v0: lowers Python code into Juv.
//! `python -c` (`ast` → JSON via `pyast`) → `.juv` source alongside:
//! foreign code becomes native Juv — same lexer → same GSP →
//! same C crystallization. `import` → comment + warn.

use juv_eval::json_parse::{from_json, Json};
use std::process::Command;

mod cc;
mod rc;
mod rcd;
mod rcd2;
mod rcd3;
mod rcd4;
mod rct;
mod rce;
mod rce2;
mod rce2b;
mod rce3;
mod rce4;
mod rce5;
mod rce6;
mod rcs;
mod rcs2;
mod rcs3;
mod rcs4;
mod rcs5;
mod rch;
mod rlx;
mod rlx2;
mod elp;
mod elpb;
mod elpe;
mod elpe2;
mod elpe2b;
mod elpe3;
mod elpe4;
mod elpe5;
mod elps;
mod elps2;
mod elps3;
mod elps4;
mod elps5;
mod elps6;
mod elps7;
mod elps8;
mod elps9;
mod elx;
mod elx2;
mod rrp;
mod rrpb;
mod rrpe;
mod rrpe2;
mod rrpe3;
mod rrpe4;
mod rrpe5;
mod rrpe6;
mod rrps;
mod rrps2;
mod rrx;
mod rmet;
mod ccd;
mod ccd2;
mod cce;
mod cce2;
mod cce3;
mod ccs;
mod ccs2;
mod ccs3;
mod ccsr;
mod clx;
mod clx2;
mod jlp;
mod jlpb;
mod jlpe;
mod jlpe2;
mod jlpe3;
mod jlpe4;
mod jlpe5;
mod jlpe6;
mod jlpe7;
mod jlps;
mod jlps2;
mod jlps3;
mod jlps4;
mod jlx;
mod jse;
mod jse2;
mod jse3;
mod jse4;
mod jse5;
mod jse6;
mod jse7;
mod jsex;
mod ll;
mod ll2;
mod lp;
mod lpf;
mod lpe;
mod lpe2;
mod lmod;
mod lps;
mod lps2;
mod lps3;
mod jsarg;
mod jsj;
mod jsj2;
mod jsl;
mod jslr;
mod jscnt;
mod jslbl;
mod jsobj;
mod jsobj2;
mod jls;
mod jsm;
mod jsm2;
mod jsm3;
mod jsm4;
mod jsm5;
mod jsp;
mod jsp2;
mod jsp3;
mod jsp4;
mod jsp5;
mod jspd;
mod jspd2;
mod jspf;
mod jspf2;
mod jsimp;
mod jspi;
mod pat;
mod pyast;
mod pyexpr;
mod pyexpr2;
mod pyexpr3;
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
mod pyimp;
mod pytok;
mod pytoke;
mod pytokf;
mod pytoks;
mod stmt;
mod stmt_extra;

/// `juv ingest [--run] <f.py|f.js>` → `<f>.juv` (then `run`).
pub fn ingest(path: Option<&String>, run: bool, strict: bool) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", juv_rt::terr!(".py/.js file missing", "fichier .py/.js manquant"));
        return 2;
    };
    let j = match if path.ends_with(".js") {
        ast_js(path)
    } else if path.ends_with(".lua") {
        ast_lua(path)
    } else if path.ends_with(".c") || path.ends_with(".h") {
        ast_c(path)
    } else if path.ends_with(".rs") {
        ast_rs(path)
    } else if path.ends_with(".jl") {
        ast_jl(path)
    } else if path.ends_with(".r") || path.ends_with(".R") {
        ast_r(path)
    } else if path.ends_with(".ex") || path.ends_with(".exs") {
        ast_ex(path)
    } else {
        ast(path)
    } {
        Ok(j) => j,
        Err(m) => {
            eprintln!("{path}: {m}");
            // Erreur localisée `N: …` → extrait de la ligne fautive.
            if let Some((n, _)) = m.split_once(':')
                .filter(|(n, _)| !n.is_empty()
                    && n.bytes().all(|b| b.is_ascii_digit()))
            {
                if let Ok(src) = juv_eval::read_source(std::path::Path::new(path)) {
                    if let Some(l) = src.lines().nth(n.trim().parse::<usize>()
                        .unwrap_or(0).saturating_sub(1))
                    {
                        eprintln!("  | {}", l.trim());
                    }
                }
            }
            return 2;
        }
    };
    let is_js = path.ends_with(".js");
    let is_py = !(path.ends_with(".js")
        || path.ends_with(".lua")
        || path.ends_with(".c")
        || path.ends_with(".h")
        || path.ends_with(".rs")
        || path.ends_with(".jl")
        || path.ends_with(".r")
        || path.ends_with(".R")
        || path.ends_with(".ex")
        || path.ends_with(".exs"));
    let mut out = vec![format!("# ingesté depuis {path} (X1 v0)")];
    if is_py {
        match pyimp::check(path, &j) {
            Ok(local) => {
                // --strict (F6) : module local = erreur, pas warning.
                if strict && !local.is_empty() {
                    eprintln!("{path}: {}", juv_rt::terr!(
                        "local import(s) refused in --strict mode: {}",
                        "import(s) local(aux) refusé(s) en --strict : {}",
                        local.join(", ")));
                    return 2;
                }
                for m in local {
                    eprintln!(
                        "{}",
                        juv_rt::terr!(
                            "ingest: local module `{m}` — run `juv ingest {m}.py` first",
                            "ingest : module local `{m}` — lancez `juv ingest {m}.py` d'abord",
                            m = m
                        )
                    );
                    out.push(format!("import \"{m}.juv\" as {m}"));
                }
            }
            Err(e) => {
                eprintln!("{path}: {e}");
                return 2;
            }
        }
    }
    if is_js {
        if let Err(e) = jsimp::check_strict(path, &j, strict) {
            eprintln!("{path}: {e}");
            return 2;
        }
    }
    if let Err(e) = stmt::stmts(&j, 0, &mut out) {
        eprintln!("ingest : {path}: {e}");
        return 2;
    }
    let mut jp = format!("{}.juv", path.rsplit_once('.').map(|(s, _)| s).unwrap_or(path));
    // B25 : `dur.juv` venu d'une AUTRE source (`dur.js`…) → écrire
    // `dur.c.juv` plutôt qu'écraser silencieusement.
    if std::path::Path::new(&jp).is_file() {
        let same = std::fs::read_to_string(&jp)
            .map(|t| t.starts_with(&format!("# ingesté depuis {path} ")))
            .unwrap_or(false);
        if !same {
            if let Some(ext) = path.rsplit_once('.').map(|(_, e)| e) {
                let jp2 = format!(
                    "{}.{ext}.juv",
                    path.rsplit_once('.').map(|(s, _)| s).unwrap_or(path)
                );
                eprintln!(
                    "{}",
                    juv_rt::terr!(
                        "ingest: {jp} exists (different source) — writing {jp2}",
                        "ingest : {jp} existe (autre source) — écriture dans {jp2}",
                        jp = jp,
                        jp2 = jp2
                    )
                );
                jp = jp2;
            }
        }
    }
    if std::fs::write(&jp, out.join("\n") + "\n").is_err() {
        eprintln!("{}", juv_rt::terr!("ingest: cannot write {jp}", "ingest : écriture de {jp} impossible"));
        return 2;
    }
    println!("{jp}");
    if run { crate::cmd::run(&[jp]) } else { 0 }
}

/// AST : parseur maison `pyp::file` d'abord (zéro dépendance) ;
/// on failure, `python -c pyast` fallback if installed.
/// `JUV_INGEST_PY=1` forces the python path (golden-diff).
fn ast(path: &str) -> Result<Json, String> {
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
fn ast_c(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    cc::file(&src)
}

/// `.js`: house parser `jsp::file` — same Python-AST Json shape
/// → same `stmt::stmts` emitter. Zero deps (no node).
fn ast_rs(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    rc::file(&src)
}

fn ast_lua(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    lp::file(&src)
}

/// `.jl`: Julia parser v0 `jlp::file` (T3) — same Json shape.
fn ast_jl(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    jlp::file(&src)
}

/// `.r`/`.R` : parseur R v0 `rrp::file` (T3).
fn ast_r(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    let j = rrp::file(&src)?;
    if std::env::var("JUV_AST").is_ok() {
        eprintln!("{j:?}");
    }
    Ok(j)
}

/// `.ex`/`.exs` : parseur Elixir v0 `elp::file` (T3-BEAM).
fn ast_ex(path: &str) -> Result<Json, String> {
    let src = juv_eval::read_source(std::path::Path::new(path))
        .map_err(|_| juv_rt::terr!("ingest : {path} unreadable", "ingest : {path} illisible"))?;
    let j = elp::file(&src)?;
    if std::env::var("JUV_AST").is_ok() {
        eprintln!("{j:?}");
    }
    Ok(j)
}

fn ast_js(path: &str) -> Result<Json, String> {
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
