//! Driver `juv ingest` : dispatch par extension → AST Json →
//! émission `stmt::stmts` → écriture `<f>.juv`.

use super::ingast::{ast, ast_c, ast_ex, ast_jl, ast_js, ast_lua, ast_r, ast_rs};
use super::{ingchk, jsimp, pyimp, stmt};

/// `juv ingest [--run] <f.py|f.js>` → `<f>.juv` (then `run`).
pub fn ingest(path: Option<&String>, run: bool, strict: bool) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", juv_rt::terr!(".py/.js file missing", "fichier .py/.js manquant"));
        return 2;
    };
    // N44 : extension inconnue → refus nommé (plus de repli
    // silencieux sur le parseur Python).
    let Some(kind) = ingchk::kind_of(path) else {
        eprintln!("{}", juv_rt::terr!(
            "{path}: unsupported file extension — expected .py/.js/.ts/.mjs/.cjs/.lua/.c/.h/.rs/.jl/.r/.ex/.exs",
            "{path}: extension non supportée — attendu .py/.js/.ts/.mjs/.cjs/.lua/.c/.h/.rs/.jl/.r/.ex/.exs"));
        return 2;
    };
    let j = match match kind {
        "js" => ast_js(path),
        "lua" => ast_lua(path),
        "c" => ast_c(path),
        "rs" => ast_rs(path),
        "jl" => ast_jl(path),
        "r" => ast_r(path),
        "ex" => ast_ex(path),
        _ => ast(path),
    } {
        Ok(j) => j,
        Err(m) => {
            eprintln!("{path}: {m}");
            if path.ends_with(".ts") || path.ends_with(".tsx") {
                eprintln!("{}", juv_rt::terr!(
                    "note: TypeScript type annotations are not supported",
                    "note : les annotations de type TypeScript ne sont pas supportées"));
            }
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
    let is_js = kind == "js";
    let is_py = kind == "py";
    // N36/N37 : metatables Lua / `factorial` Julia & co → refus
    // nommés avant émission (plus de `nom inconnu` au run).
    if matches!(kind, "lua" | "jl") {
        if let Err(e) = ingchk::check(&j, kind) {
            eprintln!("{path}: {e}");
            return 2;
        }
    }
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
