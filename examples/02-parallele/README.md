# 02 — Parallelism

[Français](README_FR.md) · **English**

`bench_pmap.juv` — Juv's causal parallelism in action: `pmap`
distributes calls over a persistent thread pool, `pfilter` filters
in parallel. No `multiprocessing`, no import, no ceremony.

```sh
juv run examples/02-parallele/bench_pmap.juv
juv run --seq examples/02-parallele/bench_pmap.juv   # force sequential
```

Typical output (8×fib(27)):

```
sequentiel : 8.6 s  (somme=1571344)
pmap       : 2.0 s  (somme=1571344)
speedup    : x4.3
pfilter    : 8 resultats au-dessus de 40000
```

Builtins used: `pmap`, `pfilter`, `now`, `sum`, `lambda`, f-strings.
Zero dependencies. Measured speedups depend on your CPU; on this
project's dev machine `pmap` beats Python `multiprocessing` by
~50× on the same workload (see `bench/` at repo root).
