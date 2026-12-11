# 07 — Méta-langage (un langage dans le langage)

**Français** · [English](README.md)

`mini_calc.juv` — le métier premier de Juv : écrire des langages.
Un interpréteur arithmétique complet en ~60 lignes lisibles :
**lexer** (texte → tokens), **parser** (descente récursive avec
priorité `*`/`/`), **eval** (évaluation directe).

```sh
juv run examples/07-meta-langage/mini_calc.juv
# 2 + 3 * (4 - 1) = 11.0
```

Le pipeline :

```
"2 + 3 * 4"  →lex→  [[num,2],[op,+],[num,3],[op,*],[num,4],[eof]]
             →parse→ (2 + (3 * 4))
             →eval→  14.0
```

Ce que ça montre :

- indexation `s[i]`, `isdigit`, `raise` sur caractère inconnu
- descente récursive partageant un état `[toks, pos]`
- des erreurs qui lèvent de vrais messages français
- retour implicite partout — `calcule` tient en une expression

Pour aller plus loin : variables (`let x =`), moins unaire,
puissance `^`, ou compilation vers `fn` — c'est exactement ainsi
que `juv ingest` pense les autres langages. Dépendances : aucune.
