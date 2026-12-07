# juv_cli

**Le binaire `juv`.** Point d'entrée utilisateur : parse les
commandes, orchestre le pipeline complet.

## Commandes

| Commande | Effet |
|---|---|
| `juv run f.juv [--seq|--par=N] [--time] [--opt] [--crystal]` | exécute ; `--opt` réécrit le graphe ; `--crystal` charge `.gspdb`, compile en C et déopte doucement |
| `juv trace f.juv [--text]` | exécute en traçant les signatures → `f.gspdb` (JUVG2 binaire ; `--text` = JUVG1 debug) |
| `juv graph f.juv` | affiche le graphe sémantique |
| `juv lex f.juv` | affiche les tokens |
| `juv test f.juv` | tests intégrés d'un fichier (trace → `.gspdb`) |
| `juv repl` | REPL : graphe cumulatif, `graph`, `save`/`load` |
| `juv opt f.juv` | affiche le graphe optimisé |
| `juv bytecode f.juv` | dump des instructions VM compilées |
| `juv metrics f.juv` | wall/cpu/pic RSS + phases load/cgen/eval |
| `juv germe f.juv` | écrit `<f>.juvgerm` (GSP+preuves par CPU) |
| `juv eclore f.juvgerm` | restaure le `.gspdb` du germe → recristal local |
| `juv ingest f.py|f.js [--run]` | traduit Python/JS → `.juv` (même GSP, cristal inclus) |

## Fichiers

| Fichier | Rôle |
|---|---|
| `main.rs` | dispatch des sous-commandes |
| `cmd.rs` | parsing des flags + exécution (`run`/`trace`/`graph`…) |
| `repl.rs` | boucle interactive (Session juv_eval) |
| `testcmd.rs` | `juv test` |

`run --crystal` : sniffe le magic du `.gspdb` (JUVG1/JUVG2), charge
le graphe + traces, appelle `juv_eval::crystal_codegen` qui compile
les fns monomorphes int en C (`[cristal → N fn compilées en C]`),
puis exécute — dispatch natif par appel, interpréteur sinon.
