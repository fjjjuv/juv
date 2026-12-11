# 03 — CLI tool (backend)

[Français](README_FR.md) · **English**

`wordcount.juv` — a real command-line tool: reads a file, counts
words, prints the top-N. The "backend" shape of Juv: scripts that
take arguments, process data, exit clean.

```sh
juv run examples/03-outil-cli/wordcount.juv -- <file> [top]
juv run examples/03-outil-cli/wordcount.juv -- ../../README.md 5
```

Script arguments come after `--` — `sys_args()` sees only that
tail (so flags like `--time` keep working for `juv` itself).

What it shows:

- `sys_args()` — CLI argument vector
- `read_lines` / `exists` — filesystem
- dicts as counters, `d.items()`, `for k, v in` unpacking
- ternary `x if cond else y`, list slicing `tri[:n]`
- an insertion sort written by hand (Juv also has `sorted`/`sort`)

Dependencies: none — runs on any file you point it at.
