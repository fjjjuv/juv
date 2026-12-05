# Juv

Un méta-langage à syntaxe famille-Python dont le moteur repose sur un
**Graphe Sémantique Persistant** : la causalité des données — et non des
threads écrits à la main — détermine le parallélisme.

```
juv run examples/fib.juv    # exécute
juv graph examples/fib.juv  # affiche le graphe sémantique
cargo test --workspace      # tests unitaires + golden + stress
```

## Architecture

| Crate | Rôle |
|---|---|
| `juv_syntax` | Lexer (indentation) + parser → AST |
| `juv_gsp` | Graphe sémantique hash-consé (content-addressed) |
| `juv_eval` | Évaluateur causal : séquentiel + parallèle (work-stealing) |
| `juv_rt` | Builtins : `print`, `len`, `range` |
| `juv_cli` | Binaire `juv` |

Contrainte maison : **aucun fichier ne dépasse ~150 lignes** — les modules
se subdivisent en sous-dossiers. Voir `docs/architecture/`.
