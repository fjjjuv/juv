//! juv — CLI du langage.
//!
//!   juv run   [--seq|--par=N] <file.juv>   executes
//!   juv graph <file.juv>                    shows the GSP
//!   juv lex   <file.juv>                    shows tokens (debug)
//!   juv test  [dir]                         golden tests
//!   juv repl                                boucle interactive

mod bapk;
mod bapk2;
mod bgen;
mod bipa;
mod bjni;
mod bkt;
mod bkt2;
mod bkt3;
mod bkt4;
mod bkt_t;
mod blex;
mod bman;
mod bmob;
mod bperms;
mod bperms_t;
mod bscan;
mod build;
mod build2;
mod bx;
mod bxpk;
mod bytecode;
mod cmd;
mod diag;
mod eclore;
mod germe;
mod ide;
mod ides;
mod ingest;
mod jsdk;
mod jsdki;
mod jsdkj;
mod lang;
mod main2;
mod metrics;
mod pkg;
mod zipw;
mod zipw2;
mod repl;
mod testcmd;
mod testdiff;
mod upd;
mod upda;
mod updp;
fn main() {
    // M9.2 — exe auto-extractible : payload `JUVAPP1` en queue
    // → extraction `.juvapp-<pid>/` + run (paquet `juv build`).
    if let Some(files) = pkg::payload() {
        std::process::exit(build2::run_payload(&files));
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    updp::passive_check();
    let code = match args.first().map(String::as_str) {
        Some("run") => cmd::run(&args[1..]),
        Some("graph") => cmd::graph(args.get(1)),
        Some("opt") => cmd::opt(args.get(1)),
        Some("trace") => cmd::trace(
            args.iter().skip(1).find(|a| !a.starts_with("--")),
            args.iter().any(|a| a == "--text"),
            args.iter().any(|a| a == "--vm"),
        ),
        Some("lex") => cmd::lex(args.get(1)),
        Some("poly") => cmd::poly(args.get(1)),
        Some("bytecode") => bytecode::bytecode(args.get(1)),
        Some("germe") => germe::germe(args.get(1)),
        Some("eclore") => eclore::eclore(args.get(1)),
        Some("metrics") => metrics::metrics(args.get(1)),
        Some("ingest") => ingest::ingest(
            args.iter().skip(1).find(|a| !a.starts_with("--")),
            args.iter().any(|a| a == "--run"),
            args.iter().any(|a| a == "--strict"),
        ),
        Some("build") => build::build(&args[1..]),
        Some("dev") => build2::dev(&args[1..]),
        Some("ide") => ide::ide(&args[1..]),
        Some("version") | Some("--version") | Some("-V") | Some("-v") => {
            println!("juv {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("update") | Some("check-update") => upd::update(&args[1..]),
        Some("upgrade") | Some("self-update") => upd::update(&["--apply".into()]),
        Some("test") => testcmd::test(args.get(1)),
        Some("lang") => lang::lang_cmd(&args[1..]),
        Some("repl") => repl::repl(),
        Some("--help") | Some("-h") | None => {
            main2::print_usage();
            0
        }
        Some(other) => {
            eprintln!("{} '{other}'", lang::t("unknown command", "commande inconnue"));
            main2::print_usage();
            2
        }
    };
    std::process::exit(code);
}
