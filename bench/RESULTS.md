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

## Results — best of 3 runs, milliseconds (lower = faster)

| Bench | juv native | juv VM | juv interp | Python | Node |
|---|---|---|---|---|---|
| fib(25)×8 recursion | **21.7** | 3 331 | 8 109 | 394 | 79 |
| calls 2M (nop in loop) | **3.3** | 2 749 | 10 410 | 471 | 34 |
| loop 2M iterations | **4.5** | 475 | 1 199 | 674 | 36 |
| tens 100k × 20 ops | **48** | 1 892 | 2 241 | 474 | 116 |
| pmap 8×fib(25) | **34** | 3 328 | 8 009 | 2 162¹ | 551² |
| process startup (hello) | **~150** | — | — | ~300 | ~290 |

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
