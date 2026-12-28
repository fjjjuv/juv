# AGENTS.md — règles projet Juv (à relire avant chaque session)

## Règle n°1 — commits : UNIQUEMENT `fjjjuv`

Tous les commits du projet sont au nom de **fjjjuv** et personne d'autre :

```
GIT_AUTHOR_NAME=fjjjuv GIT_AUTHOR_EMAIL=fjjjuv@users.noreply.github.com \
GIT_COMMITTER_NAME=fjjjuv GIT_COMMITTER_EMAIL=fjjjuv@users.noreply.github.com \
git commit -m "..."
```

Pas de `Co-Authored-By`, pas d'autre identité, jamais. La config globale
de la machine est déjà `fjjjuv <fjjjuv@users.noreply.github.com>` — ne PAS
la modifier.

## Remote

- Repo privé : `origin = https://github.com/fjjjuv/juv.git`
- Push : `git push` (credential manager a le token)

## Build & test (Windows, Git Bash)

```bash
cargo="$USERPROFILE/.cargo/bin/cargo.exe"
"$cargo" build                 # debug
"$cargo" build --release       # optimisé (benchmarks !)
"$cargo" test --workspace      # tous les tests
./target/release/juv.exe run examples/01-premiers-pas/fib.juv
./target/release/juv.exe run --seq f.juv   # séquentiel forcé
./target/debug/juv.exe test tests/golden   # golden e2e
```

Note toolchain : **windows-gnu** (pas de Visual Studio sur la machine).

## Contraintes maison

- **≤150 lignes par fichier source** — sinon on scinde en sous-dossier.
- Zéro dépendance externe pour l'instant.
- Tout nouveau langage/feature → test unitaire + golden + stress.
- Doc d'archi dans `docs/architecture/`, état dans `TRACKING.md`,
  détail des salves dans `JOURNAL.md` (local, non versionné),
  spec dans
  `CAHIER_DES_CHARGES_JUV.md` (chemins relatifs à la racine du repo).
- Le dossier parent `../` (`juv programation/`) ne contient que
  `juv/` (master), les worktrees `feat-*/juv/` et `backup/` —
  les pointeurs `.md` ont été supprimés, la canonique est ici.
- **Release** : jamais de tag à la main sans lire
  [RELEASING_FR.md](RELEASING_FR.md) — `sh installer/release.sh`
  après bump `Cargo.toml` ; les noms d'assets sont un contrat
  (site + README + `juv update` dépendent du pattern).

## Sécurité des dossiers de travail

`juv programation/` contient plusieurs checkouts — **ne jamais
les confondre** :

- `juv/` = checkout **`master`** (le repo public). Ne JAMAIS y
  éditer pour un chantier de feature — c'est le dossier stable.
- `feat-*/juv/` = **worktrees git**, un par branche/chantier.
  Tout le travail de feature se fait UNIQUEMENT dans le worktree
  de la branche courante (ex. `feat-d1-diagnostics/juv/` pour
  `feat/d1-diagnostics`).
- `backup/` = stockage froid (copies `.zip`/dossier + `.bundle`).
  **Lecture seule** — ne jamais éditer, déplacer ou supprimer.

Avant CHAQUE édition de fond et CHAQUE commit : vérifier
`git branch --show-current` — il doit correspondre à la branche
du chantier en cours, et tous les chemins utilisés doivent être
sous le worktree de cette branche. En cas de doute : `git
status` + demander, ne pas deviner.

## CI GitHub Actions — ce qu'il faut savoir (23/12/2026)

- **Runners macOS = denrée rare.** Un job `macos-*` peut rester
  >10 min en file d'attente puis être tué en « cancelled » SANS
  avoir tourné. Ce n'est PAS un échec de code : relancer le job
  (bouton re-run, ou
  `POST /repos/fjjjuv/juv/actions/runs/{id}/rerun-failed-jobs`)
  suffit quand un runner se libère.
- **Labels macOS à jour** : `macos-latest` = macOS 26 (pool réduit,
  longues files) → on épingle **`macos-15`** (GA, parc large).
  `macos-13` et `macos-14` sont retirés — ne jamais les remettre.
  Vérifier le changelog GitHub avant de changer de label.
- **`concurrency:` dans `ci.yml`** : un push annule le run
  précédent — voulu, ne pas « corriger ». Un run annulé de la sorte
  apparaît en failure/cancelled dans l'API ; le badge suit le
  dernier run COMPLET.
- **Ménage esthétique** : runs parasites supprimables via
  `DELETE /repos/fjjjuv/juv/actions/runs/{id}` ; déploiements via
  `POST /deployments/{id}/statuses {"state":"inactive"}` puis
  `DELETE /deployments/{id}`.
- **Pas de GitHub Pages** — `pages.yml` supprimé (déploiements en
  échec alors que Pages n'était même pas activé). Ne pas réactiver.
- **Pas de `gh` CLI sur la machine** — API REST + token du
  credential manager :
  `TOKEN=$(printf "protocol=https\nhost=github.com\n\n" | git credential fill | grep '^password=' | cut -d= -f2)`

## Site juv.exiuslab.com — deploiement SSH (28/12/2026)

- Repo du site : `fjjjuv/juv-site`, checkout local
  `../Site exiuslab.com/juv/` (branche `main`).
- Deploiement : **SSH uniquement, JAMAIS FTP** —
  `sh tools/ssh-deploy.sh juv` depuis `../Site exiuslab.com/`.
- Hote/cle/passphrase, mecanisme de version live
  (`assets/js/release.js` + gist `latest.json`) : tout est
  documente dans `../Site exiuslab.com/DEPLOIEMENT.md` (local).
- A chaque release, le site affiche la nouvelle version tout seul
  (fetch gist) — rien a faire sauf rafraichir le fallback
  hardcode dans les HTML (bonne pratique, pas bloquant).
