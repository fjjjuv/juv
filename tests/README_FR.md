# Tests Juv

[English](README.md) · **Français**

## Suite golden (`tests/golden/`)

Chaque `*.juv` est pairé avec `*.expected` (stdout). Tout lancer :

```bash
juv test tests/golden        # 17 suites
juv run --seq tests/golden/full.juv   # moteur séquentiel
juv run --no-vm tests/golden/full.juv # moteur tree-walk
```

`full.juv` est le **test de couverture général** — il exerce tout le
langage en un fichier : valeurs, opérateurs, strings, listes, dicts,
sets, contrôle, fonctions/lambdas, `match` destructurant, classes,
erreurs (`try/except/finally/raise`), fichiers, JSON, CSV et les
builtins DX (fs/path, `pmap`/`pfilter`, `retry`, `memoize`,
`timeout`, `run_cmd`, `date`, permissions).

La sortie est strictement déterministe — identique sur les trois
moteurs (VM par défaut, `--seq`, `--no-vm`).

## Tests unitaires

`cargo test --workspace` — 79+ tests binaires/unitaires.
