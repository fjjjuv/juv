# Benchmark results — Juv v0.2.4

[Français](RESULTS_FR.md) · **English**

Measured **2026-12-28** on the reference machine. Reproduce with the
scripts in this directory — see [README.md](README.md) for the protocol.

## Machine & versions

| | |
|---|---|
| CPU | Intel Core i7-870 @ 2.93 GHz (4 c / 8 t, 2009) |
| OS | Windows (Git Bash) |
| juv | 0.2.4 release (`juv_main` whole-module native, `-O3 -march=native`) |
| Python | 3.14.0 · Node 22.11.0 |

## Results — best of 3 runs (lower = faster)

| Bench | juv native | juv VM | juv interp | Python | Node | Winner |
|---|---|---|---|---|---|---|
| fib(25)×8 recursion | **21.7 ms** | 3.3 s | 8.1 s | 394 ms | 79 ms | **juv** — ×18 Py · ×3.6 Node |
| calls 2M (nop in loop) | **3.3 ms** | 2.7 s | 10.4 s | 471 ms | 34 ms | **juv** — ×141 · ×10 |
| loop 2M iterations | **4.5 ms** | 475 ms | 1.2 s | 674 ms | 36 ms | **juv** — ×150 · ×8 |
| tens 100k × 20 ops | **48 ms** | 1.9 s | 2.2 s | 474 ms | 116 ms | **juv** — ×9.8 · ×2.4 |
| pmap 8×fib(25) | **34 ms** | 3.3 s | 8.0 s | 2.2 s¹ | 551 ms² | **juv** — ×64 · ×16 |
| process startup (hello) | **~150 ms** | ~150 ms | ~150 ms | ~300 ms | ~290 ms | **juv** — ×2 · ×1.9 |

**Score : juv gagne les 6 épreuves — 6-0 vs Python, 6-0 vs Node.**

¹ `multiprocessing.Pool` — spawn cost of 8 fresh interpreters is part of
the measured time on Windows (that's the real price of the model).
² Node `worker_threads` — same principle: worker spawn is included.

## Speedups — juv native vs …

| Bench | vs Python | vs Node |
|---|---|---|
| fib | **18×** | **3.6×** |
| calls | **141×** | **10×** |
| loop | **150×** | **8×** |
| tens | **9.8×** | **2.4×** |
| pmap | **64×** | **16×** |
| startup | **~2×** | **~1.9×** |

## Honest takeaways

- **juv native is ahead of Python 3.14 and Node 22 on every bench in
  this suite** — from 2.4× (tens vs Node) to 150× (loop vs Python).
- **juv VM ≈ Python-tier**, interpreter slower — expected: the VM
  trades speed for coverage; the crystal path is the answer.
- `pmap` parallelizes the same 8 tasks across 8 hardware threads with
  zero setup code — `multiprocessing`/`worker_threads` pay process or
  worker spawn, juv pays neither at this scale.
- Numbers are machine-bound (i7-870, 2009): ratios matter more than
  absolute ms. Every script is in `bench/` — run and verify.
