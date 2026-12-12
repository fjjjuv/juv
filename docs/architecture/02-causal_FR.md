# Exécution causale — comment le parallélisme émerge

## Règle

Dans `f(a) + g(b)` : lhs et rhs ne partagent aucune donnée mutable (tout
est immuable par défaut) → ils sont **causalement indépendants** →
`eval_binary` tente de prendre un slot dans `PAR_BUDGET` ; si oui, rhs
part sur un `std::thread::scope`.

```
fib(n-1) + fib(n-2)
   │          │
   └─ indépendants ─┘  → 2 threads si budget dispo
        join → apply_binop
```

## Budget

`PAR_BUDGET = 2 × cœurs` (i7-870 → 8 slots). Épuisé → séquentiel.
C'est un work-stealing primitif : le haut de l'arbre récursif se
parallélise, le bas reste séquentiel (exactement le bon compromis :
spawn overhead n'est payé que là où le travail est gros).

## Pourquoi c'est sûr

- Immutabilité par défaut → pas de data race possible entre branches.
- `Env` partagé = `Arc<Mutex<HashMap>>` → Sync, lectures verrouillées.
- Les effets (`print`, assign) vivent au niveau *statement*, séquentiel.
- Court-circuits `and`/`or` restent séquentiels (dépendance causale réelle).

## Non-déterminisme

L'ordre d'exécution varie, **pas le résultat** : stress test 1 lance
fib(18) ×20 et exige 20× le même résultat.

## Limites assumées M1

- Spawn par thread (pas de pool réutilisable) — overhead ~50µs/spawn,
  acceptable car budget faible et branches grosses.
- `mut` dans un scope capturé par une expression parallèle : à durcir
  en M5 (refuser le parallélisme si la branche lit une cellule mut).
