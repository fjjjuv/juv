# Juv

**Un langage de programmation qui ressemble à Python, qui parallélise
tout seul, et qui se compile en C tout seul.**

Juv est écrit en Rust, **sans aucune dépendance externe**. Le binaire
`juv` fait tout : parser, exécuter, optimiser, tracer, compiler.

```bash
juv run examples/fib.juv        # exécute
juv run --par examples/fib.juv  # parallélisme automatique
juv trace examples/fib.juv      # observe les types réels
juv run --crystal examples/fib.juv  # compile les fonctions en C, les exécute
cargo test --workspace          # toute la suite de tests
```

## En une phrase

Tu écris du code simple comme en Python ; le moteur le transforme en
**graphe de données** (le "GSP"), trouve tout seul ce qui peut tourner
en parallèle, observe les types réels qui passent dans tes fonctions,
puis **compile les fonctions chaudes en C natif** — le tout sans que
tu aies rien à annoter.

## Pourquoi c'est différent

| Langage classique | Juv |
|---|---|
| Parallélisme = threads/locks écrits à la main | **Causalité automatique** : le graphe sait qui dépend de qui — `seq:` pour ordonner quand besoin |
| Compilation = tout ou rien | **Cristallisation progressive** : on observe les types, on compile ce qui est stable, le reste reste interprété |
| Optimiseur opaque | **Graphe inspectable** : `juv graph` montre la structure réelle du programme |
| Interop = réécrire ses libs | **Pont C** (fait) puis TMAD : buffers lisibles depuis C/Python |

## Ce que le langage sait faire aujourd'hui

Presque tout le quotidien Python : fonctions, `class` + héritage,
`try/except/finally`, `match`, décorateurs, lambdas, fermetures,
compréhensions list/dict/set, slices `l[a:b:c]`, f-strings,
paramètres par défaut et kwargs, `import "f.juv"`, sets, générateurs
eager, `with`, exceptions typées, `mut` explicite, `expr?` pour
propager `none`.

**Et ce que Python ne fait pas :** parallélisme automatique
(fib ×2.9 mesuré, zéro annotation), compilation C transparente
(fib ×150 mesuré via `--crystal`), graphe sémantique persistant
(`.gspdb` — le programme compilé survit entre les sessions).

## Comment ça marche (le pipeline)

```
fichier .juv
   │  juv_syntax : lexer (indentation) + parser → AST
   ▼
AST ─ juv_gsp : abaissé dans le Graphe Sémantique Persistant
   │             (hash-consé : deux codes identiques = un nœud)
   ▼
GSP ─ juv_eval : évaluateur causal
   │   ├── branches indépendantes → pool de threads (auto)
   │   ├── juv trace enregistre les types réels (f.gspdb)
   │   └── --crystal : juv_cgen émet du C → cc/gcc → .dll → natif
   ▼
Résultat + graphe persisté (réutilisable la fois d'après)
```

La **déopt douce** (C9) : si une fonction compilée reçoit un type
jamais vu, elle retombe sur l'interpréteur au lieu de planter —
`[déopt]` sur stderr, et sa trace s'élargit pour la re-cristallisation.

## Et les autres langages ? (question honnête)

Objectif long terme : **réutiliser ce qui existe** (modules Python,
C, npm…) sans tout réécrire. Où on en est vraiment :

- **Fait** : pont C — Juv compile ses propres fonctions en C et les
  charge. C'est la rampe technique des ponts suivants.
- **Fait (v0)** : **TMAD** — buffers binaires auto-descriptifs
  (`docs/tmad/SPEC.md`) : Juv les écrit (`buf_write`), les lecteurs
  de référence C (`tmad.h`) et Python (`tmad.py`) les relisent.
  Échange par fichier aujourd'hui ; mémoire partagée zéro-copie après.
- **Fait (B8)** : `foreign "lib.dll": f(a, b) -> int` — FFI C
  déclaratif (n'importe quelle .dll/.so : C, C++, Rust, Zig, Go…).
- **Fait (M7 v1)** : `foreign "python:math": sqrt(x) -> float` et
  `foreign "node:crypto": f() -> ty` — **workers persistants** (un
  process `python -u`/`node` vivant par session, protocole
  lignes-JSON — plus de spawn par appel) avec **objets distants** :
  un résultat non-sérialisable devient un handle Juv dont les
  méthodes (`h.update(x)`), l'indexation (`h[k]`, `h[k]=v`) et les
  attributs (`h.attr`) s'exécutent dans le runtime étranger —
  `createHash("sha256").update("juv").digest("hex")` marche tel
  quel. Tout module installé (pip, npm, natifs `node:`) est
  appelable ; noms validés anti-injection.
- **Honnêteté** : "importer un module npm et l'exécuter en zéro-copie"
  n'existe nulle part — un module Python exige d'embarquer CPython.
  Juv visera l'interop **sans réécrire**, pas la magie impossible.

## Architecture (un crate = une responsabilité)

| Crate | Rôle | Fichiers clés |
|---|---|---|
| `juv_syntax` | Lexer indentation + parser → AST | `lexer/`, `parser/` |
| `juv_gsp` | Graphe sémantique hash-consé, e-classes, persistance JUVG2 | `graph.rs`, `egraph.rs`, `persist/` |
| `juv_eval` | Évaluateur causal + pool threads + traces + dispatch natif | `eval_*.rs`, `pool.rs`, `traces.rs` |
| `juv_cgen` | Émission C, compilation cc/gcc/clang, chargement .dll | `emit*.rs`, `native.rs` |
| `juv_rt` | Builtins (print, len, range, I/O, maths…) | `builtins.rs`, `*fns.rs` |
| `juv_cli` | Binaire `juv` : run/graph/lex/test/repl/opt/trace | `cmd.rs`, `repl.rs` |

Chaque crate a son `README.md` détaillé. Voir aussi
`docs/architecture/` (vision, GSP, causalité) et `TRACKING.md`
(avancement case par case — `[x]` fait, `[ ]` à faire).

## Règles du projet

- **Zéro dépendance externe** — tout est écrit maison (parseur,
  format binaire, ordonnanceur, FFI).
- **≤ ~150 lignes par fichier** — un module qui grossit se scinde.
- Messages d'erreur en **français**. Commits signés `fjjjuv`.
- Tests partout : unitaires par crate, golden e2e, stress ×20.

Licence Apache-2.0.
