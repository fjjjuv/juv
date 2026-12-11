# 07 — Meta-language (a language in the language)

[Français](README_FR.md) · **English**

`mini_calc.juv` — Juv's core trade: writing languages. A complete
arithmetic interpreter in ~60 readable lines: **lexer** (text →
tokens), **parser** (recursive descent with `*`/`/` precedence),
**eval** (direct evaluation).

```sh
juv run examples/07-meta-langage/mini_calc.juv
# 2 + 3 * (4 - 1) = 11.0
```

The pipeline:

```
"2 + 3 * 4"  →lex→  [[num,2],[op,+],[num,3],[op,*],[num,4],[eof]]
             →parse→ (2 + (3 * 4))
             →eval→  14.0
```

What it shows:

- indexing `s[i]`, `isdigit`, `raise` on unknown chars
- recursive-descent functions sharing a `[toks, pos]` state list
- error paths that raise real French messages
- implicit return everywhere — `calcule` is one expression

Extend it: variables (`let x =`), unary minus, `^` power, or
compile to `fn` — this is exactly how `juv ingest` thinks about
other languages. Dependencies: none.
