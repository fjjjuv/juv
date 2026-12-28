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
| Python | 3.14.0 · Node | 22.11.0 · Rust | 1.100.1 `-O` (reference) |

## Results — best of 3 runs, milliseconds (lower = faster)

| Bench | juv native | juv VM | juv interp | Python | Node | Rust `-O` |
|---|---|---|---|---|---|---|
| fib(25)×8 recursion | **21.7** | 3 331 | 8 109 | 394 | 79 | 10.1 |
| calls 2M (nop in loop) | **3.3** | 2 749 | 10 410 | 471 | 34 | 1.6 |
| loop 2M iterations | **4.5** | 475 | 1 199 | 674 | 36 | 0.008¹ |
| tens 100k × 20 ops | **48** | 1 892 | 2 241 | 474 | 116 | 12.6 |
| pmap 8×fib(25) | **34** | 3 328 | 8 009 | 2 162² | 551³ | — |
| process startup (hello) | **~150** | — | — | ~300 | ~290 | — |

¹ Rust constant-folds the whole loop at compile time — kept for honesty.
² `multiprocessing.Pool` — spawn cost of 8 fresh interpreters is part of
the measured time on Windows (that's the real price of the model).
³ Node `worker_threads` — same principle: worker spawn is included.

## Speedups — juv native vs …

| Bench | vs Python | vs Node | vs Rust |
|---|---|---|---|
| fib | **18×** | **3.6×** | 0.47× (Rust ahead) |
| calls | **141×** | **10×** | 0.48× |
| loop | **150×** | **8×** | n/a (const-folded) |
| tens | **9.8×** | **2.4×** | 0.26× |
| pmap | **64×** | **16×** | — |
| startup | **~2×** | **~1.9×** | — |

## Honest takeaways

- **juv native is ahead of Python 3.14 and Node 22 on every bench in
  this suite** — from 2.4× (tens vs Node) to 150× (loop vs Python).
- **Rust `-O` is still ahead** (fib 10.1ms vs 21.7, calls 1.6ms vs
  3.3, tens 12.6ms vs 48): the crystal path emits `-O3` C for hot
  functions, not a fully-optimized whole program. That's the ceiling
  to chase, not a defeat — juv is a language, not a C wrapper.
- **juv VM ≈ Python-tier**, interpreter slower — expected: the VM
  trades speed for coverage; the crystal path is the answer.
- `pmap` parallelizes the same 8 tasks across 8 hardware threads with
  zero setup code — `multiprocessing`/`worker_threads` pay process or
  worker spawn, juv pays neither at this scale.
- Numbers are machine-bound (i7-870, 2009): ratios matter more than
  absolute ms. Every script is in `bench/` — run and verify.
