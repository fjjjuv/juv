//! juv — CLI du langage.
//!
//!   juv run   [--seq|--par=N] <file.juv>   exécute
//!   juv graph <file.juv>                    affiche le GSP
//!   juv lex   <file.juv>                    affiche les tokens (debug)
//!   juv test  [dir]                         golden tests
//!   juv repl                                boucle interactive

mod cmd;
mod repl;
mod testcmd;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("run") => cmd::run(&args[1..]),
        Some("graph") => cmd::graph(args.get(1)),
        Some("opt") => cmd::opt(args.get(1)),
        Some("trace") => cmd::trace(
            args.iter().skip(1).find(|a| !a.starts_with("--")),
            args.iter().any(|a| a == "--text"),
        ),
        Some("lex") => cmd::lex(args.get(1)),
        Some("test") => testcmd::test(args.get(1)),
        Some("repl") => repl::repl(),
        Some("--help") | Some("-h") | None => {
            print_usage();
            0
        }
        Some(other) => {
            eprintln!("commande inconnue '{other}'");
            print_usage();
            2
        }
    };
    std::process::exit(code);
}

fn print_usage() {
    eprintln!(
        "juv — méta-langage causal\n\
         \n\
         usage:\n\
         \x20 juv run   [--seq|--par=N] <file.juv>   exécute\n\
         \x20 juv graph <file.juv>                    affiche le graphe sémantique\n\
         \x20 juv opt   <file.juv>                    affiche le graphe optimisé\n\
         \x20 juv trace [--text] <file.juv>           exécute + traces → .gspdb (JUVG2, --text=JUVG1)\n\
         \x20 juv lex   <file.juv>                    affiche les tokens\n\
         \x20 juv test  [dir]                         lance les golden tests\n\
         \x20 juv repl                                boucle interactive\n"
    );
}
