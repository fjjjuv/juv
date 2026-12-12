# GSP — Persistent Semantic Graph

## Representation

A `Vec<Node>` + a `HashMap<NodeKind, NodeId>`. `intern(kind, line)`:
if the kind already exists → returns the old NodeId, else push.

```
source : a = n - 1 ; b = n - 1 ; c = n - 1
GSP    : %1 Int(1) ; %2 Ident(n) ; %3 Binary{Sub, %2, %1}
         Assign{a→%3}, Assign{b→%3}, Assign{c→%3}   ← 3 pointers, 1 node
```

## Why it's powerful

- **Structural equality = integer comparison** (NodeId == NodeId).
- **Minimal memory**: repetitions cost nothing (stress test 4:
  2000 identical expressions → a few nodes).
- **Incrementality base**: a recompiled file reuses unchanged
  nodes → perfect caching later.
- **Equality-saturation base (M3)**: equivalent forms will graft
  onto the same e-classes.

## Roadmap

- M1 ✔ in-memory hash-consed DAG
- M2 ✔ **JUVG2** home-grown binary persistence (LEB128 varints —
  the graph survives across sessions; SQLite rejected: zero-dep)
- M3 ✔ e-classes v0 (union-find + congruence, canonical extraction,
  anti-explosion budgets) — next: learned cost (I-2)
- M4 ✔ `TRC|fn|sig` records in the `.gspdb` — persisted traces
- Next → proof nodes and accumulated proofs (I-6), graph
  reduction embedded in the Germe (I-7)
