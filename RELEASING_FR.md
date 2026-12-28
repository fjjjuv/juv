# Sortir une version de Juv

**Français** · [English](RELEASING.md)

Tout ce qui est en aval — le site, les liens de téléchargement du
README/WIKI, `juv update`, le tap Homebrew — est **automatique**.
Ce fichier est le contrat qui garantit que ça reste vrai. À lire
avant de toucher aux releases, aux noms d'assets ou au workflow.

## Le rituel — une seule commande

```bash
# 1. bumper `version` dans Cargo.toml, commit, push sur main
# 2. puis :
sh installer/release.sh [notes.md]
```

`installer/release.sh` fait **tout** : gardes (tree propre,
synchronisé avec origin) → builds Windows + Linux-musl →
installeur Inno Setup → paquets `.tar.gz`/`.run`/`.deb` → tag
`vX.Y.Z` + push → release GitHub → upload de **tous** les assets →
mise à jour du gist `latest.json` (canal `juv update`) →
réinstallation locale. Idempotent — relançable sans risque.

Le tag `vX.Y.Z` pointe sur un **commit de merge signé par GitHub**
(badge « Verified » sur la page release) : `release.sh` crée une
branche `release/vX.Y.Z` avec les notes
(`docs/releases/vX.Y.Z.md`), ouvre une PR et la merge via l'API —
seuls les commits produits côté GitHub (web-flow, clé
B5690EEEBB952194) sont signés ; un `git tag` poussé depuis un
commit local ne l'est jamais. Ne pas tagger à la main.

Ensuite le workflow GitHub `release-packages` (déclenché par le
tag) ajoute les assets **macOS** (`.pkg` + `.tar.gz`, arm64 &
x86_64), rafraîchit le gist, et bump la version dans
`README.md`, `README_FR.md`, `WIKI.md`, `WIKI_FR.md` — pushé sur
`main` automatiquement.

Le site (juv.exiuslab.com) n'a **rien à faire** : `release.js`
interroge `releases/latest` à chaque visite et réécrit tous les
liens de téléchargement, badges et mentions de version. Si l'API
GitHub est injoignable, il retombe silencieusement sur la release
précédente — les vieux assets ne sont jamais supprimés, donc rien
ne fait jamais 404.

## Contrat de nommage des assets — NE PAS renommer

`release.js` et les liens du README matchent les assets par
pattern de nom (`<famille>-<version>-<plateforme>.<ext>`). Garder
exactement ces formes :

| Asset | Produit par |
|---|---|
| `juv.exe` | release.sh (binaire Windows brut, non versionné) |
| `Juv-Setup-X.Y.Z.exe` | release.sh → Inno Setup (build local) |
| `install.sh` | release.sh upload `installer/install.sh` |
| `juv-X.Y.Z-linux-x86_64.run` / `-aarch64.run` | release.sh → `mk_run.sh` |
| `juv-X.Y.Z-linux-x86_64.tar.gz` / `-aarch64.tar.gz` | release.sh |
| `juv_X.Y.Z_amd64.deb` / `juv_X.Y.Z_arm64.deb` | release.sh → `mk_deb.sh` |
| `juv-X.Y.Z-macos-arm64.tar.gz` / `.pkg` | job `macos` du workflow |
| `juv-X.Y.Z-macos-x86_64.tar.gz` / `.pkg` | job `macos` du workflow |

Remarques :

- `juv.exe` et `install.sh` sont **non versionnés** → URLs
  éternelles.
- Tout le reste embarque le semver. Le regex tolère n'importe quel
  `X.Y.Z`, donc bumper les versions est safe ; **renommer le
  pattern** (ex. `juv-windows-setup.exe`) casse silencieusement
  les liens du site et du README.
- Si un asset `.run`/`.deb`/`.pkg` manque sur une release, le site
  continue de pointer vers la version précédente — dégradation
  gracieuse, jamais de 404.

## Tap Homebrew

`fjjjuv/homebrew-juv` (`Formula/juv.rb`) épingle la version + les
sha256 des assets `.tar.gz`. Si le secret `HOMEBREW_TOKEN` est
défini, le workflow le bump automatiquement ; sinon le mettre à
jour à la main — `brew bump` a besoin de la nouvelle URL **et** du
sha256 de chaque `.tar.gz` (`shasum -a 256`).

**Piège sha256** : le job linux du workflow ré-uploade ses propres
builds (`--clobber`) → les `.tar.gz` live ≠ `dist/` local (le sha
diffère). Toujours calculer le sha256 sur les assets **live**,
téléchargés depuis la release, après la fin de
`release-packages` — jamais depuis `dist/`.

## Checklist par release

- [ ] Version bumpée dans `Cargo.toml`, commitée, pushée.
- [ ] `sh installer/release.sh` exécuté jusqu'au bout (sortie verte).
- [ ] Attendre le workflow `release-packages` → assets macOS +
      commit de bump README/WIKI.
- [ ] Sans `HOMEBREW_TOKEN` : bumper `Formula/juv.rb` à la main.
- [ ] Vérifier : `https://juv.exiuslab.com/installer` affiche le
      nouveau badge en quelques secondes ; télécharger un asset.

## Si quelque chose cloche

- Le site affiche encore l'ancienne version → hoquet API GitHub
  ou rate limit ; ça se répare tout seul à la visite suivante.
  Vérifier `release.js` dans le repo `juv-site`.
- Liens README en 404 → job `readme` du workflow en échec ; voir
  les logs Actions.
- `juv update` dit « à jour » à tort → job gist sauté : secret
  `GIST_TOKEN` absent/expiré (release.sh le couvre en local de
  toute façon).
