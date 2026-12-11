# 01 — First steps

[Français](README_FR.md) · **English**

The language tour — five small programs, each focused on one idea.
No dependencies, no setup: `juv run <file>`.

| File | Shows |
|------|-------|
| `hello.juv` | The smallest possible program |
| `fib.juv` | `def`, `if`, recursion |
| `features.juv` | Functions, lists, `while`, `elif`, builtins (`abs`, `type`…) |
| `m1_plus.juv` | Methods on values (`xs.push`), index assignment, `break`/`continue`, f-strings |
| `calc.juv` | REPL calculator: `input`, `match` destructuring, implicit return |

Run any of them:

```sh
juv run examples/01-premiers-pas/fib.juv
juv run examples/01-premiers-pas/calc.juv   # interactive: "2 + 3"
```

Reading order if you're new: `hello` → `fib` → `features` →
`m1_plus` → `calc`.
