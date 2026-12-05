# Coloration syntaxique Juv (F6)

Grammaire TextMate (`vscode/syntaxes/juv.tmLanguage.json`) — le format
standard lu par VS Code, Sublime Text, TextMate, Zed et la plupart des
éditeurs modernes.

## Couverture

- Mots-clés : `def class lambda foreign mut seq global`, contrôle
  `if/elif/else/while/for/in/match/case/break/continue`, flux
  `return/yield/pass/raise/del`, `try/except/finally/with/assert`,
  `import/from/as`, logiques `and/or/not/is`
- Littéraux : `true false none`, nombres `1_000`, `3.14`
- Chaînes `'…'` `"…"`, f-strings `f"…"` avec interpolation `{expr}`
  (accolades échappées `{{`/`}}` reconnues)
- Commentaires `#`, décorateurs `@d`, opérateurs (`** // -> ? …`)
- Builtins : `print len range enumerate map filter …` (table complète)
- `def`/`class` colorent le nom déclaré (fonction/classe)

## VS Code

```powershell
# lien symbolique vers l'extension (dev) — Windows admin :
cmd /c mklink /D "%USERPROFILE%\.vscode\extensions\juv-language" ^
  "...\juv\editors\vscode"
# ou copier editors/vscode → %USERPROFILE%\.vscode\extensions\juv-language
```

Puis recharger la fenêtre (`Ctrl+Shift+P` → *Reload Window*). Les
`.juv` sont colorés ; indentation automatique après `:` et paires
de crochets/chaînes configurées (`language-configuration.json`).

## Sublime Text

Convertir en `.sublime-syntax` (PackageDev) ou copier le JSON dans
`Packages/User/juv.tmLanguage` — Sublime lit TextMate directement.

## Autres

Tout éditeur compatible TextMate : pointer `juv.tmLanguage.json`
(extension `.juv`, scope `source.juv`).
