# Architecture Juv — vue d'ensemble

```
file.juv ──► juv_syntax ──► AST ──► juv_gsp ──► GSP ──► juv_eval ──► sortie
             (lexer+parser)        (lowering)         (éval causale)
                                                    ▲
                                              juv_rt (builtins, RtValue)
```

## Décisions de fond

1. **Le GSP est hash-consé** : chaque sous-expression unique n'existe qu'une
   fois. Content-addressing → base de la compilation incrémentale future.
2. **L'immutabilité par défaut** rend l'exécution causale sûre : deux
   sous-expressions sans lien causal peuvent partir en parallèle sans
   data-race possible.
3. **RtValue vit dans juv_rt**, pas dans l'évaluateur : frontière propre
   vers le futur TMAD (tissu mémoire auto-descriptif).
4. **Le parallélisme est un budget, pas une décision** : `PAR_BUDGET`
   (≈2×cœurs) borne les tâches en vol ; sur 1 cœur, tout est séquentiel.
5. **`seq` est le seul contrôle d'ordre explicite** — l'inverse de tous les
   langages (eux : séquentiel par défaut + `par` explicite ; nous :
   parallèle par défaut + `seq` explicite quand l'ordre compte).

## Règle des 150 lignes

Aucun fichier source ne dépasse ~150 lignes. Un module qui grossit se
scinde en sous-dossier (`lexer/` → cursor + scan + words ;
`parser/` → expr + atom + stmt). Ça force des frontières de
responsabilité nettes et facilite la revue/debug.

## Carte des crates

| Crate | Entrée | Sortie | Ne doit JAMAIS dépendre de |
|---|---|---|---|
| juv_syntax | texte | AST | gsp, eval |
| juv_gsp | AST | graphe dédupliqué | eval |
| juv_rt | — | RtValue + builtins | syntax, gsp, eval |
| juv_eval | GSP | exécution | syntax (via gsp seulement pour op-codes) |
| juv_cli | args | code retour | — |

## Limites connues de M1 (assumées)

- Appels multi-lignes non supportés (1 statement = 1 ligne).
- `#` dans une chaîne = coupure commentaire (fix prévu : scanner quote-aware).
- `x: int` lu mais non vérifié (cristallisation = M4).
- Pas d'index `l[i]`, pas de `l.append` méthode — `push(l, x)` builtin.
