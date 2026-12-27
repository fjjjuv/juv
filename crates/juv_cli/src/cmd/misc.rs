//! `juv graph` / `juv poly` / `juv opt` / `juv lex` — inspection commands.

use super::*;
use super::runflags::load_costs;

/// `juv graph file.juv` — dump du GSP.
pub fn graph(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match load(path) {
        Ok((g, _)) => {
            println!("{}", juv_rt::terr!("{} nodes\n{}", "{} nœuds\n{}", g.len(), g.dump()));
            0
        }
        Err(code) => code,
    }
}

/// `juv poly file.juv` — IR polyédrique (M8) : nids de boucles
/// `range` affines, refs `A[i]`, vecteurs de distance (T4).
pub fn poly(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match load(path) {
        Ok((g, root)) => {
            let (nests, deps) = juv_gsp::poly_analyze(&g, root);
            print!("{}", juv_gsp::poly_report(&nests, &deps));
            0
        }
        Err(code) => code,
    }
}

/// `juv opt file.juv` — dump of the optimized graph (constant
/// folding, dead code) — visualizes the M3 rewrite.
pub fn opt(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match load(path) {
        Ok((mut g, _)) => {
            load_costs(path, &mut g); // I-2: learned cost if .gspdb
            let o = juv_gsp::optimize(&g);
            println!("{}", juv_rt::terr!("{} → {} nodes\n{}", "{} → {} nœuds\n{}", g.len(), o.len(), o.dump()));
            0
        }
        Err(code) => code,
    }
}

/// `juv lex file.juv` — debug lexer.
pub fn lex(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", crate::lang::t(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    let Ok(src) = juv_eval::read_source(std::path::Path::new(path)) else {
        eprintln!("{}", juv_rt::terr!("cannot read '{path}'", "impossible de lire '{path}'"));
        return 2;
    };
    match lex_src(&src).and_then(|t| parse(&t).map(|_| t)) {
        Ok(toks) => {
            for t in &toks {
                // `u32::MAX` = colonne sans sens (Newline/Eof).
                let col = if t.span.col == u32::MAX {
                    "-".to_string()
                } else {
                    t.span.col.to_string()
                };
                println!("{}:{col} {:?}", t.span.line, t.kind);
            }
            0
        }
        Err(e) => {
            crate::diag::report(path, e.span.line, e.span.col, &e.msg, None);
            1
        }
    }
}
