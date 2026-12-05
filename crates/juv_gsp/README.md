# juv_gsp

**Le Graphe Sémantique Persistant — la mémoire du programme.**
L'AST est abaissé ici en nœuds hash-consés : deux sous-expressions
identiques partagent le même `NodeId` (dédup mémoire + détection
gratuite de code commun, même entre fichiers).

## Fichiers

| Fichier | Rôle |
|---|---|
| `node.rs` | `NodeKind` : tous les nœuds (exprs, stmts, FnDef, module…) |
| `graph.rs` | `Graph` : table content-addressed `NodeKind -> NodeId` |
| `lower.rs` | AST → GSP (`lower_module`) |
| `children.rs` | itération/remplacement des enfants d'un nœud |
| `egraph.rs` | e-classes : union-find + fermeture de congruence + budgets D6 |
| `ufind.rs` | structure union-find (find/union, path compression) |
| `rewrite.rs` | `optimize(g)` : pliage constant + code mort |
| `persist.rs` | façade save/load JUVG1 texte |
| `persist/binio.rs` | primitives binaires (varints LEB128, lecteur tolérant) |
| `persist/binenc.rs` / `bindec.rs` | JUVG2 binaire (`.gspdb`) |
| `persist/codec.rs` / `decode.rs` | JUVG1 texte (debug) |

## Concepts

- **Hash-consing** : `add(Int 2, Int 3)` n'existe qu'une fois dans le
  graphe → optimisations et traces s'appliquent à tous les usages.
- **E-classes (M3)** : `a==b` et `b==a`, `-(-x)` et `x` fusionnent ;
  extraction canonique dans `optimize`. Budgets : `MAX_CLASS`,
  `MAX_ITERS`, `MAX_SIG_DEPTH` (anti-explosion).
- **Persistance JUVG2** : binaire maison (varints), magic `JUVG2`,
  corruption → `Err` propre. JUVG1 texte gardé pour le debug.
- **Traces M4** : records `TRC|fn|sig` persistés dans le `.gspdb`.
