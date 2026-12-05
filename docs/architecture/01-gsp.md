# GSP — Graphe Sémantique Persistant

## Représentation

Un `Vec<Node>` + un `HashMap<NodeKind, NodeId>`. `intern(kind, line)` :
si le kind existe déjà → retourne l'ancien NodeId, sinon push.

```
source : a = n - 1 ; b = n - 1 ; c = n - 1
GSP    : %1 Int(1) ; %2 Ident(n) ; %3 Binary{Sub, %2, %1}
         Assign{a→%3}, Assign{b→%3}, Assign{c→%3}   ← 3 pointeurs, 1 nœud
```

## Pourquoi c'est puissant

- **Égalité structurelle = comparaison d'entiers** (NodeId == NodeId).
- **Mémoire minimale** : les répétitions ne coûtent rien (stress test 4 :
  2000 expressions identiques → quelques nœuds).
- **Base de l'incrémentalité** : un fichier recompilé réutilise les nœuds
  inchangés → cache parfait plus tard.
- **Base de la saturation d'égalité (M3)** : les formes équivalentes se
  grefferont sur les mêmes e-classes.

## Évolution

- M1 ✔ DAG hash-consé en mémoire
- M2 ✔ persistance **JUVG2** binaire maison (varints LEB128 — le
  graphe survit entre sessions ; SQLite écarté : zéro-dépendance)
- M3 ✔ e-classes v0 (union-find + congruence, extraction canonique,
  budgets anti-explosion) — suite : coût appris (I-2)
- M4 ✔ records `TRC|fn|sig` dans le `.gspdb` — traces persistées
- Suite → nœuds-preuves et preuves accumulées (I-6), réduction de
  graphe embarquée dans le Germe (I-7)
