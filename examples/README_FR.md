# Exemples Juv

**Français** · [English](README.md)

Neuf mini-projets exécutables et documentés — des premiers pas
jusqu'à la méta-programmation. Chaque dossier a son propre
`README.md`/`README_FR.md` (le quoi/pourquoi/comment).

| # | Projet | Ce qu'il montre |
|---|--------|-----------------|
| 01 | [premiers-pas](01-premiers-pas/) | Premiers pas — `hello`, `fib`, `calc` (REPL, `match`), tour `features`, runtime `m1_plus` |
| 02 | [parallele](02-parallele/) | `pmap`/`pfilter` — vrai speedup parallèle sur `fib(27)` ×8 |
| 03 | [outil-cli](03-outil-cli/) | `wordcount` — un vrai outil CLI (`sys_args`, comptage dict, tri insertion) |
| 04 | [api-client](04-api-client/) | `api_fetch` — HTTP GET, `{code, body}`, `jparse`, retry |
| 05 | [sitegen](05-sitegen/) | Générateur de site statique — `.md` → `.html` via `ls`/`read_file`/`write_file` |
| 06 | [data-pipeline](06-data-pipeline/) | ETL CSV — `csv_read`/`csv_write`, dicts d'agrégats, rapports |
| 07 | [meta-langage](07-meta-langage/) | `mini_calc` — lexer + parseur descendant écrit *en* Juv |
| 08 | [app-manifest](08-app-manifest/) | manifeste `app {}` → paquets natifs via `juv build` |
| 09 | [mediabox](09-mediabox/) | vraie app Android — navigateur/lecteur WebView piloté depuis le PC + pont `has_permission` |

```sh
juv run examples/01-premiers-pas/hello.juv      # le plus simple
juv run examples/03-outil-cli/wordcount.juv -- README.md 5
cd examples/06-data-pipeline && juv run pipeline.juv
```

Couverture complète du langage : `tests/golden/full.juv`
(17 suites golden via `juv test tests/golden`).
Suite de benchmarks multi-langages : [`bench/`](../bench/).
