# 05 — Static site generator (frontend)

[Français](README_FR.md) · **English**

`sitegen.juv` — the "frontend" job in ~40 lines: read Markdown
sources, emit HTML pages with a shared template. The same work a
static site generator does.

```sh
cd examples/05-sitegen
juv run sitegen.juv
# → dist/index.html, dist/a-propos.html
```

Structure:

```
contenu/*.md     → sources (drop any .md here — one page per file)
sitegen.juv      → the generator (lexer-less, line-oriented)
dist/            → generated output (gitignored content)
```

What it shows:

- `ls("contenu/*.md")` — glob listing (returns basenames)
- `read_lines`/`write_file`/`mkdir`/`join_path`/`basename` — fs
- string slicing `l[3:]`, `startswith`, `replace`, `join`
- an HTML template as a plain Juv function — `page/2`

Extend it: add `### → h3`, `**bold**`, a nav bar built from the
file list. Dependencies: none.
