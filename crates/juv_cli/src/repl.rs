//! `juv repl` — interactive loop over a persistent `Session`.
//!
//! The GSP is cumulative: state survives between inputs, repeated
//! expressions cost one node (hash-consing).
//! A `:` line ending opens a block: enter until an empty line.

use juv_eval::Session;
use std::io::{BufRead, Write};

/// Launches the REPL on stdin/stdout.
pub fn repl() -> i32 {
    let mut session = Session::new();
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    println!("{}", juv_rt::terr!("juv repl — persistent graph active. 'exit' to quit, 'graph' to dump.", "juv repl — graphe persistant actif. 'exit' pour quitter, 'graph' pour dump."));
    loop {
        print!("juv> ");
        let _ = stdout.flush();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
            break; // EOF
        }
        let line = line.trim_end().to_string();
        match line.trim() {
            "" => continue,
            "exit" | "quit" => break,
            "graph" => {
                println!("{}", juv_rt::terr!("{} nodes\n{}", "{} nœuds\n{}", session.graph().len(), session.graph().dump()));
                continue;
            }
            cmd if cmd.starts_with("save ") => {
                let p = cmd[5..].trim();
                match session.save_graph(p) {
                    Ok(()) => println!("graphe sauvegardé → {p}"),
                    Err(e) => eprintln!("save: {e}"),
                }
                continue;
            }
            cmd if cmd.starts_with("load ") => {
                let p = cmd[5..].trim();
                match session.load_graph(p) {
                    Ok(()) => println!("{}", juv_rt::terr!("graph loaded ({} nodes)", "graphe chargé ({} nœuds)", session.graph().len())),
                    Err(e) => eprintln!("load: {e}"),
                }
                continue;
            }
            _ => {}
        }
        // Multi-line block if the line ends with ':'
        let mut src = line;
        if src.trim_end().ends_with(':') {
            read_block(&stdin, &mut src, &mut stdout);
        }
        match session.eval_source(&src) {
            Ok(Some(v)) => println!("{v}"),
            Ok(None) => {}
            Err(e) => eprintln!("{}", juv_rt::terr!("error: {e}", "erreur: {e}")),
        }
    }
    0
}

/// Reads an indented block until an empty line.
fn read_block(stdin: &std::io::Stdin, src: &mut String, out: &mut std::io::Stdout) {
    loop {
        print!("...  ");
        let _ = out.flush();
        let mut l = String::new();
        if stdin.lock().read_line(&mut l).unwrap_or(0) == 0 || l.trim().is_empty() {
            break;
        }
        src.push('\n');
        src.push_str(l.trim_end());
    }
}
