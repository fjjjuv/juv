# Benchmarks

**Français** · [English](README.md)

La suite de comparaison inter-langages — le même vrai calcul en
Juv, Python 3.14, Node 22 et Rust `-O`. Zéro triche : chaque
script mesure le travail réel, les résultats sont reproductibles.

| Bench | Juv | Python | Node | Rust |
|-------|-----|--------|------|------|
| fib(25)×8 récursion | `fib.juv` | `py_fib.py` | `js_fib.mjs` | `rs_fib.rs` |
| 2M appels (nop en boucle) | `calls.juv` | `py_calls.py` | `js_calls.mjs` | `rs_calls.rs` |
| boucle 2M itérations | `loop.juv` | `py_loop.py` | `js_loop.mjs` | `rs_loop.rs` |
| tenseur 100k ×20 ops | `tens.juv` | `py_tens.py` | `js_tens.mjs` | `rs_tens.rs` |
| pmap 8×fib(25) | `par.juv` | `py_par.py` (multiprocessing) | `js_par.mjs` (worker_threads) | — |

Derniers chiffres mesurés : [RESULTS_FR.md](RESULTS_FR.md) (v0.2.4, 28/12/2026).

Protocole (3 runs à chaud chacun) :

```sh
juv trace bench/fib.juv          # une fois — enregistre les signatures (.gspdb)
juv run --time bench/fib.juv     # chemin natif (compilé)
juv run --time --no-crystal fib.juv   # VM pure
juv run --time --no-vm bench/fib.juv  # interpréteur
python bench/py_fib.py && node bench/js_fib.mjs
rustc -O bench/rs_fib.rs -o rs_fib && ./rs_fib
```

Les derniers chiffres mesurés sont dans
[TRACKING.md](../TRACKING.md) — certaines notes citent ces
scripts sous leurs anciens noms `tmp_*` (mêmes fichiers, renommés).
