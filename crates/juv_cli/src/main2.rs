//! `juv --help` usage text (en/fr) — split from `main.rs`
//! (150-line cap).

use crate::lang;

pub(crate) fn print_usage() {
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
