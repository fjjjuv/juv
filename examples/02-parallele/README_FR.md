# 02 — Parallélisme

**Français** · [English](README.md)

`bench_pmap.juv` — le parallélisme causal de Juv en action :
`pmap` répartit les appels sur un pool de threads persistant,
`pfilter` filtre en parallèle. Pas de `multiprocessing`, pas
d'import, pas de cérémonie.

```sh
juv run examples/02-parallele/bench_pmap.juv
juv run --seq examples/02-parallele/bench_pmap.juv   # force séquentiel
```

Sortie typique (8×fib(27)) :

```
sequentiel : 8.6 s  (somme=1571344)
pmap       : 2.0 s  (somme=1571344)
speedup    : x4.3
pfilter    : 8 resultats au-dessus de 40000
```

Builtins utilisés : `pmap`, `pfilter`, `now`, `sum`, `lambda`,
f-strings. Zéro dépendance. Le speedup dépend de votre CPU ; sur
la machine de dev du projet, `pmap` bat Python `multiprocessing`
d'environ ×50 à charge égale (voir `bench/` à la racine du dépôt).
