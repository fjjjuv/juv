# Gouvernance Juv

## Principes

- **Vision** : méta-langage universel (voir README + cahier des
  charges) — simplicité d'écriture, puissance interne, interop
  tous-langages par couches d'ABI. Pas de recadrage défensif.
- **Zéro dépendance externe** au cœur Rust — jamais d'exception
  sans décision explicite du mainteneur.
- **Fichiers source ≤ ~150 lignes** ; messages d'erreur en anglais
  par défaut (français via `juv lang fr` / `JUV_LANG=fr`).
- **Chaque salve** : tests verts + TRACKING/README à jour + commit
  signé `fjjjuv`. Fichiers scratch hors du repo.

## Décisions

- Les jalons se livrent en versions incrémentales (`v0`, `v1`…) —
  honnêteté sur le périmètre, jamais de « pas encore possible »
  pour une couche d'architecture planifiée : elle est « trajectoire ».
- `TRACKING.md` est l'état de vérité : `[x]` = fait **et testé**,
  `[ ]` = ouvert (avec le détail fait/reste en ligne).
- Perf publiée mesurée sur l'i7-870 (doctrine Juv-870 : optimiser
  en partant du bas).

## Contribution

- Rust stable-gnu ; `cargo build` + `cargo test` doivent rester verts.
- Style : compact, commentaires en anglais pour le « pourquoi ».
- Interop : une nouvelle couche/runtime = d'abord via le patron
  `worker.rs` (lignes-JSON), natif ensuite si le coût le justifie.
