# Juv editor support (F6)

**[Français](README.md)** · English

## One-command install

```bash
juv ide
```

The extension files are **embedded in the `juv` binary** — it
detects every VS Code-family IDE on the machine (`.vscode`,
`.windsurf`, `.devin`, `.cursor`, `.vscodium`…) and writes
`fjjjuv.juv-language-<version>/` into each `extensions/` dir.
Nothing to download, nothing to copy by hand.

Then: `Ctrl+Shift+P` → `Developer: Reload Window`. `juv ide`
**never touches** the IDE's global settings — no theme is forced;
`juv ide --remove` uninstalls the extension and strips the legacy
`"workbench.iconTheme": "juv-icons"` left by older versions.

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
- Comments `#`, decorators `@d`, operators (`** // -> ? …`)
- Builtins `print len range enumerate map filter …` (full table)
  + `app {}` manifest keys highlighted
- `def`/`class` color the declared name (function/class)

## File icon — `.juv` brand mark

`icons/juv-icon.svg` — stylized J as a flow ribbon between graph
nodes (GSP), cyan→indigo gradient on deep slate: legible at 16 px,
own background → a single file works on light and dark themes.

- **Language selector / tab / explorer**: automatic
  (`contributes.languages[].icon` — zero config, works with any
  icon theme).
- **Icon theme**: Juv forces none. For a dedicated explorer icon,
  associate `*.juv` in a complete theme — e.g. *Material Icon
  Theme*:

```json
"material-icon-theme.files.associations": {
  "*.juv": "../../icons/juv-icon.svg"
}
```

Works in every VS Code-family IDE (VS Code, Windsurf, Devin Desktop,
Cursor, VSCodium) — install the `vscode/` folder as an extension
(folder copy or `vsce package` → `.vsix`).

## VS Code — manual/dev install

```powershell
# symlink the extension for dev (Windows admin):
cmd /c mklink /D "%USERPROFILE%\.vscode\extensions\juv-language" ^
  "...\juv\editors\vscode"
# or copy editors/vscode → %USERPROFILE%\.vscode\extensions\juv-language
```

Then reload the window. `.juv` files are colorized; auto-indent
after `:` and bracket/string pairs are configured
(`language-configuration.json`).

## Daily update check

`extension.js` runs once a day (shared flag `~/.juv/update.flag`
with the CLI — one fetch serves both). If a newer release exists
it proposes « Mettre à jour » → `juv update --apply` in a terminal
(or opens the release page when `juv` isn't on PATH).

## Sublime Text

Convert to `.sublime-syntax` (PackageDev) or copy the JSON into
`Packages/User/juv.tmLanguage` — Sublime reads TextMate natively.

## Other editors

Any TextMate-compatible editor: point `juv.tmLanguage.json`
(extension `.juv`, scope `source.juv`).
