# Juv tests

**[Français](README_FR.md)** · English

## Golden suite (`tests/golden/`)

Each `*.juv` pairs with `*.expected` (stdout). Run all:

```bash
juv test tests/golden        # 17 suites
juv run --seq tests/golden/full.juv   # sequential engine
juv run --no-vm tests/golden/full.juv # tree-walk engine
```

`full.juv` is the **general coverage test** — it exercises the whole
language in one file: values, operators, strings, lists, dicts, sets,
control flow, functions/lambdas, destructuring `match`, classes,
errors (`try/except/finally/raise`), files, JSON, CSV, and the DX
builtins (fs/path, `pmap`/`pfilter`, `retry`, `memoize`, `timeout`,
`run_cmd`, `date`, permissions).

Output is strictly deterministic — identical on all three engines
(default VM, `--seq`, `--no-vm`).

## Unit tests

`cargo test --workspace` — 79+ binary/unit tests across crates.
