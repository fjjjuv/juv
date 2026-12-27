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
mod blex;
mod bman;
mod bmob;
mod bscan;
mod build;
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
mod metrics;
mod pkg;
mod zipw;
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
        std::process::exit(build::run_payload(&files));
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
        Some("dev") => build::dev(&args[1..]),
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
            print_usage();
            0
        }
        Some(other) => {
            eprintln!("{} '{other}'", lang::t("unknown command", "commande inconnue"));
            print_usage();
            2
        }
    };
    std::process::exit(code);
}
fn print_usage() {
    if lang::en() {
        eprintln!(
            "juv — causal meta-language\n\
             \n\
             usage:\n\
             \x20 juv run   [--seq|--par=N|--vm] <file.juv> [-- args…]   run\n\
             \x20 juv graph <file.juv>                    print the semantic graph\n\
             \x20 juv opt   <file.juv>                    print the optimized graph\n\
             \x20 juv trace [--text|--vm] <file.juv>      run + traces → .gspdb (JUVG2, --text=JUVG1, --vm=VM)\n\
             \x20 juv lex   <file.juv>                    print tokens\n\
             \x20 juv poly  <file.juv>                   polyhedral IR: nests + deps (M8)\n\
             \x20 juv bytecode <file.juv>                op listing (VM ahead)\n\
             \x20 juv germe <file.juv>                   writes <file>.juvgerm (I-7)\n\
             \x20 juv eclore <file.juvgerm>              hatch: drops the .gspdb → per-CPU crystal\n\
             \x20 juv metrics <file.juv>                 run + peak RSS/cpu\n\
             \x20 juv ingest [--run|--strict] <f.py|.js|.lua|.c|.rs|.jl|.R|.exs>  lowers to .juv (X1)\n\
             \x20 juv test  [dir]                         run golden tests\n\
             \x20 juv build <os>                          installable app (exe/apk/xapk/ELF/ipa)\n\
             \x20 juv ide                                 install .juv highlighting + icon in IDEs\n\
             \x20 juv version | --version | -v            print version\n\
             \x20 juv update [--apply]                    check (+ apply) latest version\n\
             \x20 juv upgrade                             = update --apply\n\
             \x20 juv lang   [en|fr]                      show/set display language (~/.juv/config)\n\
             \x20 juv repl                                interactive loop\n\
             \n\
             lang: JUV_LANG=en|fr, or `juv lang fr` (default: English)\n\
             cache: JUV_CACHE_DIR=<dir> holds `.cg*.dll` hot crystals (default: next to the source)\n\
             \n\
             syntax: import \"x.juv\" as x | import x   lambda v: e   walk(p) → [p,[dirs],[files]]\n\
             builtins: jmath(op,…): sqrt floor ceil round trunc abs sign pow max min\n\
             \x20        log log2 log10 exp sin cos tan asin acos atan atan2 cbrt hypot expm1 log1p random\n\
             \x20        big(n): exact bignum — big_add/big_mul/… for ints past i64\n"
        );
        return;
    }
    eprintln!(
        "juv — méta-langage causal\n\
         \n\
         usage:\n\
         \x20 juv run   [--seq|--par=N|--vm] <file.juv> [-- args…]   exécute\n\
         \x20 juv graph <file.juv>                    affiche le graphe sémantique\n\
         \x20 juv opt   <file.juv>                    affiche le graphe optimisé\n\
         \x20 juv trace [--text|--vm] <file.juv>      exécute + traces → .gspdb (JUVG2, --text=JUVG1, --vm=VM)\n\
         \x20 juv lex   <file.juv>                    affiche les tokens\n\
         \x20 juv poly  <file.juv>                   IR polyédrique : nids + dépendances (M8)\n\
         \x20 juv bytecode <file.juv>                listing d'ops (VM à venir)\n\
         \x20 juv germe <file.juv>                   écrit <file>.juvgerm (I-7)\n\
         \x20 juv eclore <file.juvgerm>              éclosion : pose le .gspdb → cristal par-CPU\n\
         \x20 juv metrics <file.juv>                 run + pic RSS/cpu (Juv-870)\n\
         \x20 juv ingest [--run|--strict] <f.py|.js|.lua|.c|.rs|.jl|.R|.exs>  abaisse en .juv (X1)\n\
         \x20 juv test  [dir]                         lance les golden tests\n\
         \x20 juv build <os>                          app installable (exe/apk/xapk/ELF/ipa)\n\
         \x20 juv ide                                 installe coloration + icône .juv dans l'IDE\n\
         \x20 juv version | --version | -v            affiche la version\n\
         \x20 juv update [--apply]                    vérifie (+ applique) la dernière version\n\
         \x20 juv upgrade                             = update --apply (installe la nouvelle version)\n\
         \x20 juv lang   [en|fr]                      affiche/change la langue (~/.juv/config)\n\
         \x20 juv repl                                boucle interactive\n\
         \n\
         langue : JUV_LANG=en|fr ou `juv lang fr` (défaut : anglais)\n\
         cache : JUV_CACHE_DIR=<rep> héberge les cristaux `.cg*.dll` (défaut : à côté du source)\n\
         \n\
         syntaxe : import \"x.juv\" as x | import x   lambda v: e   walk(p) → [p,[dirs],[files]]\n\
         builtins : jmath(op,…) : sqrt floor ceil round trunc abs sign pow max min\n\
         \x20         log log2 log10 exp sin cos tan asin acos atan atan2 cbrt hypot expm1 log1p random\n\
         \x20         big(n) : bignum exact — big_add/big_mul/… pour les entiers > i64\n"
    );
}
