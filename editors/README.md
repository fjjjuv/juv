# Juv editor support — coloration syntaxique (F6)

[English](README_EN.md) · **Français**

## Installation en une commande

```bash
juv ide
```

Les fichiers de l'extension sont **embarqués dans le binaire
`juv`** — la commande détecte tous les IDE de la famille VS Code
sur la machine (`.vscode`, `.windsurf`, `.devin`, `.cursor`,
`.vscodium`…) et écrit `fjjjuv.juv-language-0.1.0/` dans chaque
dossier `extensions/`. Rien à télécharger, rien à copier à la main.

Puis : `Ctrl+Shift+P` → `Developer: Reload Window`, et
`File Icon Theme` → **Juv Icons** pour les icônes de l'explorateur.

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

## Icône `.juv`

`icons/juv-icon.svg` — J stylisé en flux de nœuds (graphe GSP),
cyan `#22d3ee` + ambre `#facc15` sur slate `#1e293b` : lisible à
16 px, fond propre → un seul fichier pour thèmes clair et sombre.

- **Barre de langue / sélecteur** : automatique
  (`contributes.languages[].icon` — aucun réglage).
- **Explorateur de fichiers** : `Ctrl+Shift+P` → *File Icon Theme*
  → **Juv Icons** (thème `icon-theme.json`, associé à `.juv` et
  `app.juv`).

## Sublime Text

Convertir en `.sublime-syntax` (PackageDev) ou copier le JSON dans
`Packages/User/juv.tmLanguage` — Sublime lit TextMate directement.

## Autres

Tout éditeur compatible TextMate : pointer `juv.tmLanguage.json`
(extension `.juv`, scope `source.juv`).
