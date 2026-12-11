# 05 — Générateur de site statique (frontend)

**Français** · [English](README.md)

`sitegen.juv` — le travail « frontend » en ~40 lignes : lire des
sources Markdown, produire des pages HTML avec un gabarit partagé.
Le métier d'un générateur de site statique, en clair.

```sh
cd examples/05-sitegen
juv run sitegen.juv
# → dist/index.html, dist/a-propos.html
```

Structure :

```
contenu/*.md     → les sources (déposez n'importe quel .md — une page par fichier)
sitegen.juv      → le générateur (ligne par ligne)
dist/            → la sortie générée
```

Ce que ça montre :

- `ls("contenu/*.md")` — glob (rend les basenames)
- `read_lines`/`write_file`/`mkdir`/`join_path`/`basename` — fs
- slicing `l[3:]`, `startswith`, `replace`, `join`
- un gabarit HTML = une simple fonction Juv — `page/2`

Pour aller plus loin : `### → h3`, `**gras**`, une barre de nav
construite depuis la liste des fichiers. Dépendances : aucune.
