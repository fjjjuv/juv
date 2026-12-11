# 03 — Outil CLI (backend)

**Français** · [English](README.md)

`wordcount.juv` — un vrai outil en ligne de commande : lit un
fichier, compte les mots, affiche le top-N. La forme « backend »
de Juv : des scripts qui prennent des arguments, traitent des
données, sortent proprement.

```sh
juv run examples/03-outil-cli/wordcount.juv -- <fichier> [top]
juv run examples/03-outil-cli/wordcount.juv -- ../../README.md 5
```

Les arguments du script viennent après `--` — `sys_args()` ne voit
que cette queue (les flags comme `--time` restent pour `juv`).

Ce que ça montre :

- `sys_args()` — le vecteur d'arguments CLI
- `read_lines` / `exists` — système de fichiers
- les dicts comme compteurs, `d.items()`, dépaquetage `for k, v in`
- le ternaire `x if cond else y`, le slicing `tri[:n]`
- un tri insertion écrit à la main (Juv a aussi `sorted`/`sort`)

Dépendances : aucune — marche sur n'importe quel fichier.
