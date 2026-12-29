# Benchmarks

[Français](README_FR.md) · **English**

The cross-language comparison suite — same real computation in
Juv, Python 3.14 and Node 22. No tricks: each script measures
the actual work, results are reproducible by anyone.

| Bench | Juv | Python | Node |
|-------|-----|--------|------|
| fib(25)×8 recursion | `fib.juv` | `py_fib.py` | `js_fib.mjs` |
| 2M calls (nop in loop) | `calls.juv` | `py_calls.py` | `js_calls.mjs` |
| 2M-iteration loop | `loop.juv` | `py_loop.py` | `js_loop.mjs` |
| 100k tensor ×20 ops | `tens.juv` | `py_tens.py` | `js_tens.mjs` |
| pmap 8×fib(25) | `par.juv` | `py_par.py` (multiprocessing) | `js_par.mjs` (worker_threads) |

Latest measured numbers: [RESULTS.md](RESULTS.md) (v0.2.4, 2026-12-28).

Protocol (3 warm runs each):

```sh
juv trace bench/fib.juv          # once — records signatures (.gspdb)
juv run --time bench/fib.juv     # native path (compiled)
juv run --time --no-crystal bench/fib.juv   # pure VM
juv run --time --no-vm bench/fib.juv  # interpreter
python bench/py_fib.py && node bench/js_fib.mjs
```

Latest measured results live in [TRACKING.md](../TRACKING.md) —
these scripts are referenced by their old `tmp_*` names in some
notes (same files, renamed).
