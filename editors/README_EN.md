# Juv editor support (F6)

**[Français](README.md)** · English

## One-command install

```bash
juv ide
```

The extension files are **embedded in the `juv` binary** — it
detects every VS Code-family IDE on the machine (`.vscode`,
`.windsurf`, `.devin`, `.cursor`, `.vscodium`…) and writes
`fjjjuv.juv-language-0.1.0/` into each `extensions/` dir.
Nothing to download, nothing to copy by hand.

Then: `Ctrl+Shift+P` → `Developer: Reload Window`, and
`File Icon Theme` → **Juv Icons** for explorer icons.

TextMate grammar (`vscode/syntaxes/juv.tmLanguage.json`) — the
standard format read by VS Code, **Windsurf/Devin IDE**, Sublime
Text, TextMate, Zed and most modern editors.

## Coverage

- Keywords: `def class lambda foreign mut seq global`, control
  `if/elif/else/while/for/in/match/case/break/continue`, flow
  `return/yield/pass/raise/del`, `try/except/finally/with/assert`,
  `import/from/as`, logic `and/or/not/is`
- Literals: `true false none`, numbers `1_000`, `3.14`
- Strings `'…'` `"…"`, f-strings `f"…"` with `{expr}` interpolation
  (escaped `{{`/`}}` braces recognized)
- Builtins + `app {}` manifest keys highlighted

## File icon — `.juv` brand mark

`icons/juv-icon.svg` — stylized J as a flow ribbon between graph
nodes (GSP), cyan→indigo gradient on deep slate: legible at 16 px,
own background → a single file works on light and dark themes.

- **Language selector/status bar**: automatic
  (`contributes.languages[].icon` — zero config).
- **File explorer**: `Ctrl+Shift+P` → *File Icon Theme* →
  **Juv Icons** (`icon-theme.json`, bound to `.juv` and `app.juv`).

Works in every VS Code-family IDE (VS Code, Windsurf, Devin Desktop,
Cursor, VSCodium) — install the `vscode/` folder as an extension
(folder copy or `vsce package` → `.vsix`).

## Sublime Text

Convert to `.sublime-syntax` (PackageDev) or copy the JSON into
`Packages/User/juv.tmLanguage` — Sublime reads TextMate natively.

## Other editors

Any TextMate-compatible editor: point `juv.tmLanguage.json`
(extension `.juv`, scope `source.juv`).
