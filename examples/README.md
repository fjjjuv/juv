# Juv examples

**[Français](README_FR.md)** · English

Nine small projects, each a runnable, documented mini-program —
from first steps to meta-programming. Every folder has its own
`README.md`/`README_FR.md` with the what/why/how.

| # | Project | What it shows |
|---|---------|---------------|
| 01 | [premiers-pas](01-premiers-pas/) | First steps — `hello`, `fib`, `calc` (REPL, `match`), `features` tour, `m1_plus` runtime |
| 02 | [parallele](02-parallele/) | `pmap`/`pfilter` — real parallel speedup on `fib(27)` ×8 |
| 03 | [outil-cli](03-outil-cli/) | `wordcount` — a real CLI tool (`sys_args`, dict counting, insertion sort) |
| 04 | [api-client](04-api-client/) | `api_fetch` — HTTP GET, `{code, body}`, `jparse`, retry logic |
| 05 | [sitegen](05-sitegen/) | Static site generator — `.md` → `.html` via `ls`/`read_file`/`write_file` |
| 06 | [data-pipeline](06-data-pipeline/) | CSV ETL — `csv_read`/`csv_write`, aggregation dicts, report files |
| 07 | [meta-langage](07-meta-langage/) | `mini_calc` — lexer + recursive-descent parser written *in* Juv |
| 08 | [app-manifest](08-app-manifest/) | `app {}` manifest → `juv build` native packages |
| 09 | [mediabox](09-mediabox/) | real Android app — PC-controlled WebView browser/media player + `has_permission` bridge |

```sh
juv run examples/01-premiers-pas/hello.juv      # simplest
juv run examples/03-outil-cli/wordcount.juv -- README.md 5
cd examples/06-data-pipeline && juv run pipeline.juv
```

Full language coverage check: `tests/golden/full.juv`
(17 golden suites run by `juv test tests/golden`).
Cross-language speed suite: [`bench/`](../bench/).
