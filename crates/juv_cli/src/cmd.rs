//! Commandes du CLI : run / graph / lex.
//! (test et repl sont dans `testcmd.rs` et `repl.rs`.)

use juv_eval::{run_module_at, set_par_budget};
use juv_gsp::{lower_module, Graph, NodeId};
use juv_syntax::{lex as lex_src, parse};
use std::path::Path;

/// Charge un fichier, le parse et le descend dans le GSP.
/// Retourne (graphe, racine) ou code d'erreur.
pub(crate) fn load(path: &str) -> Result<(Graph, NodeId), i32> {
    let src = std::fs::read_to_string(Path::new(path)).map_err(|e| {
        eprintln!("impossible de lire '{path}': {e}");
        2
    })?;
    let module = match juv_syntax::parse_source(&src) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{path}:{e}");
            return Err(1);
        }
    };
    let mut g = Graph::new();
    let root = lower_module(&mut g, &module);
    Ok((g, root))
}

/// Extrait le fichier et les flags : `--seq`, `--par[=N]`, `--time`, `--opt`.
/// Retourne (fichier, budget_opt, show_time, optimize).
fn file_and_par(args: &[String]) -> Result<(String, Option<usize>, bool, bool), i32> {
    let mut par = None;
    let mut file = None;
    let mut show_time = false;
    let mut opt = false;
    for a in args {
        match a.as_str() {
            "--seq" => par = Some(0),
            "--par" => par = Some(usize::MAX - 1), // auto → 2×cœurs
            "--time" => show_time = true,
            "--opt" => opt = true,
            s if s.starts_with("--par=") => {
                let n = s[6..].parse::<usize>().unwrap_or(0);
                par = Some(if n == usize::MAX { usize::MAX - 1 } else { n });
            }
            _ => file = Some(a.clone()),
        }
    }
    let Some(f) = file else {
        eprintln!("fichier .juv manquant");
        return Err(2);
    };
    Ok((f, par, show_time, opt))
}

/// `juv run [--seq|--par=N|--time|--opt] file.juv`
pub fn run(args: &[String]) -> i32 {
    let (file, par, show_time, opt) = match file_and_par(args) {
        Ok(v) => v,
        Err(c) => return c,
    };
    if let Some(b) = par {
        if b != usize::MAX - 1 {
            set_par_budget(b);
        }
    }
    let t = std::time::Instant::now();
    let code = match load(&file).and_then(|(mut g, mut root)| {
        if opt {
            // Réécriture du GSP : pliage constant + code mort (M3-v0)
            g = juv_gsp::optimize(&g);
            root = g.root.unwrap_or(root);
        }
        // Base = répertoire du fichier → `import "lib.juv"` relatif.
        let base = Path::new(&file)
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf();
        run_module_at(&mut g, root, &base).map_err(|e| {
            eprintln!("erreur: {e}");
            1
        })
    }) {
        Ok(()) => 0,
        Err(code) => code,
    };
    if show_time {
        eprintln!("[juv: {} en {:?}]", file, t.elapsed());
    }
    code
}

/// `juv graph file.juv` — dump du GSP.
pub fn graph(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .juv manquant");
        return 2;
    };
    match load(path) {
        Ok((g, _)) => {
            println!("{} nœuds\n{}", g.len(), g.dump());
            0
        }
        Err(code) => code,
    }
}

/// `juv trace file.juv` — exécute en enregistrant les signatures
/// observées, puis affiche les candidates à la cristallisation.
pub fn trace(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .juv manquant");
        return 2;
    };
    juv_eval::set_tracing(true);
    match load(path).and_then(|(mut g, root)| {
        let base = Path::new(path.as_str())
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf();
        run_module_at(&mut g, root, &base).map_err(|e| {
            eprintln!("erreur: {e}");
            1
        })
    }) {
        Ok(()) => {
            eprintln!("\n--- traces ---\n{}", juv_eval::dump_traces());
            0
        }
        Err(code) => code,
    }
}

/// `juv opt file.juv` — dump du graphe optimisé (pliage constant,
/// code mort) — visualise la réécriture M3.
pub fn opt(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .juv manquant");
        return 2;
    };
    match load(path) {
        Ok((g, _)) => {
            let o = juv_gsp::optimize(&g);
            println!("{} → {} nœuds\n{}", g.len(), o.len(), o.dump());
            0
        }
        Err(code) => code,
    }
}

/// `juv lex file.juv` — debug lexer.
pub fn lex(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .juv manquant");
        return 2;
    };
    let Ok(src) = std::fs::read_to_string(path) else {
        eprintln!("impossible de lire '{path}'");
        return 2;
    };
    match lex_src(&src).and_then(|t| parse(&t).map(|_| t)) {
        Ok(toks) => {
            for t in &toks {
                println!("{}:{} {:?}", t.span.line, t.span.col, t.kind);
            }
            0
        }
        Err(e) => {
            eprintln!("{path}:{e}");
            1
        }
    }
}
