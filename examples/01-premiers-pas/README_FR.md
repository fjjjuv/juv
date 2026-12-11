# 01 — Premiers pas

**Français** · [English](README.md)

Le tour du langage — cinq petits programmes, chacun centré sur une
idée. Aucune dépendance, aucune installation : `juv run <fichier>`.

| Fichier | Montre |
|---------|--------|
| `hello.juv` | Le plus petit programme possible |
| `fib.juv` | `def`, `if`, récursion |
| `features.juv` | Fonctions, listes, `while`, `elif`, builtins (`abs`, `type`…) |
| `m1_plus.juv` | Méthodes sur valeurs (`xs.push`), affectation d'index, `break`/`continue`, f-strings |
| `calc.juv` | Calculatrice REPL : `input`, `match` destructurant, retour implicite |

Lancer n'importe lequel :

```sh
juv run examples/01-premiers-pas/fib.juv
juv run examples/01-premiers-pas/calc.juv   # interactif : "2 + 3"
```

Ordre de lecture si vous débutez : `hello` → `fib` → `features` →
`m1_plus` → `calc`.
