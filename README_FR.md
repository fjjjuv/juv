# Juv

[English](README.md) · **Français**

> **Simple à écrire comme Python, natif C à l'exécution** — et il
> importe votre code Python, JavaScript, C ou Rust existant au lieu
> de le remplacer. `juv build` transforme un dossier en vraies apps
> installables pour Windows, Linux, Android, iOS et macOS. À prendre
> en main en un après-midi ; la puissance suit : graphes causaux,
> tenseurs, GPU et recompilation native.

![ci](https://github.com/fjjjuv/juv/actions/workflows/ci.yml/badge.svg)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![core](https://img.shields.io/badge/core-Rust-orange)
![deps](https://img.shields.io/badge/deps-0-brightgreen)

## Pourquoi Juv

Juv est un langage de programmation **et** une toolchain. Le pari :
tout ce qui est long, complexe ou répétitif ailleurs devient un
seul appel — pendant que le moteur en dessous reste radicalement
simple.

- **Une syntaxe déjà connue** — `def`/`class`/`match` façon Python,
  retour implicite, f-strings, déstructuration. Pas de
  `if __name__`, pas de boilerplate, pas de plugin, pas de config.
- **Parallèle par défaut** — le runtime causal exécute seul le
  travail indépendant ; `seq` est le *seul* mot-clé d'ordre explicite.
- **Un seul binaire fait tout** — exécuter des scripts, tester,
  packager des apps pour 5 OS, self-update, configurer l'IDE.
- **Zéro dépendance externe** — tout le workspace tient en ~62k
  lignes de Rust sur 521 fichiers, Apache-2.0, messages d'erreur en anglais par
  défaut (français via `juv lang fr` ou `JUV_LANG=fr`).
- **Polyglotte par construction** — `juv ingest` abaisse Python
  (parité stdlib complète), JS, Lua, C, Rust, Julia, R, Elixir dans
  le même graphe causal ; `foreign` appelle le C directement. Pas de
  jardin clos, pas de dépendance à un gestionnaire de paquets.
- **Deux publics, un langage** — `examples/01-premiers-pas/` met un
  débutant en route en quelques minutes ; le même runtime expose
  aux utilisateurs avancés graphes causaux, tenseurs n-dim,
  dispatch GPU automatique et recompilation native `.gspdb`.

## Tout est inclus

Les 90 % ennuyeux des vrais programmes tiennent en un appel :

| Domaine | Builtins |
|---|---|
| Fichiers & chemins | lecture/écriture, `basename`/`dirname`/`join_path`/`mkdir`/`rm`/`cp`/`mv`/`ls` (glob), `is_dir`, `csv_read`/`csv_write` |
| Réseau | `http_get`/`http_post` → `{code, body}` via la pile TLS de l'OS |
| Robustesse | `retry`, `timeout`, `memoize`, `pmap`/`pfilter` (ordonné, pool de threads) |
| Temps & système | `now`/`date`/`fmt_time`, `sleep`, `run_cmd`/`sh` → `{out, err, code}` |
| Textes & données | `split`/`strip`/`replace`, `map`/`filter`/`reduce`, sets, dicts |
| Calcul | tenseurs n-dim (`n_*`), **GPU auto** (Vulkan→CUDA→Metal→OpenCL, fallback CPU), bignum exact, mémoire partagée `shm_*` zéro-copie |
| Interop | `foreign` C + callbacks, ponts Python/Node, hôte wasm maison + Component Model |

## De vraies apps — `juv build`

Un manifeste `app {}` plus tes fichiers `.juv` devient un
artefact installable — aucune toolchain à installer à la main :

| Cible | Résultat |
|---|---|
| Windows | `.exe` auto-extractible (installateur GUI disponible) |
| Linux x86_64 / ARM64 | binaires ELF statiques musl |
| Android | **`.apk` + `.xapk` signés** — javac→d8→aapt→zipalign→apksigner ; SDK/NDK/JDK auto-installés dans `~/.juvsdk` |
| iOS | `.ipa` — non signé en local, signé via le workflow GitHub `macos` généré (ou n'importe quel Mac) |
| macOS | `.pkg` universel + `tar.gz` — produits par la CI de release |

Chaque outil du pipeline est embarqué, généré ou auto-installé :
cibles musl via rustup pour Linux, `~/.juvsdk` pour Android.
Rien à télécharger, rien à configurer.

## Démarrage rapide

**[📦 Releases](https://github.com/fjjjuv/juv/releases)** — un
paquet par OS, clique pour télécharger :

| OS | Paquet | Installation |
|---|---|---|
| Windows | [Juv-Setup-0.1.4.exe](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.1.4.exe) | assistant GUI : licence → PATH → IDE |
| Windows | [juv.exe](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | autonome — exécute du `.juv` sans rien d'autre |
| Linux x86_64 | [juv-0.1.4-linux-x86_64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.4-linux-x86_64.run) | `sh juv-*.run` → `~/.local/bin` + PATH |
| Linux ARM64 | [juv-0.1.4-linux-aarch64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.4-linux-aarch64.run) | pareil — Raspberry Pi, serveurs ARM |
| Debian/Ubuntu | [amd64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.1.4_amd64.deb) / [arm64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.1.4_arm64.deb) | double-clic → Software, ou `sudo dpkg -i` |
| macOS | [Juv-0.1.4.pkg](https://github.com/fjjjuv/juv/releases/latest/download/Juv-0.1.4.pkg) / [juv-0.1.4-macos-universal.tar.gz](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.4-macos-universal.tar.gz) | produits par la CI release (`macos-14`) — installateur .pkg GUI universel arm64+x86_64 |
| Linux (archives) | [.tar.gz x86_64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.4-linux-x86_64.tar.gz) / [.tar.gz ARM64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.4-linux-aarch64.tar.gz) / [install.sh](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | style rustup/deno |

Puis :

```bash
juv --version
juv run hello.juv      # exécute un script — la VM est le moteur par défaut
juv test tests/golden  # 17 suites golden e2e
juv build windows      # package un dossier d'app → vrai .exe
juv ide                # syntaxe + icône dans chaque IDE détecté
juv update             # vérifie les nouveautés (--apply installe)
```

Le plus petit programme :

```juv
print("hello, juv")
```

## Exemples

Huit mini-projets documentés — `juv run examples/<dossier>/<fichier>.juv`
(index + README par projet : [examples/](examples/)) :

| Projet | Montre |
|---|---|
| `01-premiers-pas/` | premiers pas — `hello`, `fib`, `calc` REPL, tour `features` |
| `02-parallele/` | `pmap`/`pfilter` — vrai speedup parallèle |
| `03-outil-cli/` | `wordcount` — un vrai outil CLI |
| `04-api-client/` | `api_fetch` — HTTP + JSON + retry |
| `05-sitegen/` | générateur de site statique `.md` → `.html` |
| `06-data-pipeline/` | ETL CSV — lire/agréger/rapport/écrire |
| `07-meta-langage/` | `mini_calc` — un lexer+parseur écrit en Juv |
| `08-app-manifest/` | `app {}` → paquets natifs via `juv build` |

Couverture complète : `tests/golden/full.juv`. Suite de
benchmarks multi-langages : [bench/](bench/).

## Sous le capot

```
fichier.juv → juv_syntax → AST → juv_gsp → GSP → juv_eval → sortie
                                     ▲
                               juv_rt (builtins, RtValue)
```

Le **GSP est hash-consé** : chaque sous-expression unique
n'existe qu'une fois — la base de la compilation incrémentale.
Trois moteurs d'exécution : **VM** bytecode (défaut pour les
fonctions compilables), interpréteur, et **codegen C**
(`juv build`/`--opt`, ≈×150 mesuré sur fib(25)). Une voie
« cristal » (`refondre`, traces `.gspdb`) apprend les signatures
réelles et recompile le code chaud en natif.

| Crate | Rôle |
|---|---|
| `juv_syntax` | lexer + parser → AST |
| `juv_gsp` | AST → graphe causal dédupliqué |
| `juv_rt` | `RtValue` + tous les builtins |
| `juv_eval` | évaluation causale/parallèle |
| `juv_cgen` | codegen C natif |
| `juv_ffi` | pont ABI C / JNI (`libjuv`) |
| `juv_cli` | ligne de commande `juv` |

Et des front-ends : `juv ingest` abaisse du code étranger (Python
avec parité stdlib complète, JS v1→v18, Lua, C, Rust, Julia, R,
Elixir…) dans le même GSP — l'interopérabilité par construction,
pas par binding.

## Développer

```bash
cargo build --release     # produit target/release/juv(.exe)
cargo test --workspace    # tous les tests
juv run examples/01-premiers-pas/calc.juv # essaie
juv test tests/golden     # golden e2e
```

Règles de la maison : fichiers ≤150 lignes, zéro dépendance
externe, messages d'erreur en français, chaque feature livrée avec
tests unitaires + golden + stress. Voir [GOVERNANCE.md](GOVERNANCE.md)
pour le workflow.

## Documentation

- **[WIKI_FR.md](WIKI_FR.md)** / [WIKI.md](WIKI.md) — guide complet + dépannage
- **[docs/INDEX_FR.md](docs/INDEX_FR.md)** — carte complète de la doc
- [docs/api/builtins.md](docs/api/builtins.md) — référence des builtins
- [docs/architecture/](docs/architecture/) — vision, GSP, modèle causal, interop, packaging
- [docs/tmad/SPEC.md](docs/tmad/SPEC.md) — spec du langage
- [editors/README.md](editors/README.md) — setup IDE (`juv ide`)
- [TRACKING.md](TRACKING.md) — feuille de route · [JOURNAL.md](JOURNAL.md) — journal des sessions

## Communauté

- [Code de conduite](CODE_OF_CONDUCT_FR.md) · [Contribuer](CONTRIBUTING_FR.md) · [Sécurité](SECURITY_FR.md)
- [GOVERNANCE.md](GOVERNANCE.md) — vision + règles de décision

## Projet

- **~62 000 lignes de Rust** dans 521 fichiers, 7 crates — parseur,
  évaluateur/VM, builtins runtime, noyau GSP, codegen C, CLI,
  pont FFI — plus ~2 900 lignes d'exemples et tests `.juv`.
- Chaque push est validé par la CI sur windows/ubuntu/macos
  (+ windows-gnu) : `cargo test`, 3 moteurs d'exécution, 17 golden
  e2e, `juv build` natif et cross.
- Règles du dépôt : fichiers ≤150 lignes, zéro dépendance externe,
  commits au nom de `fjjjuv`. Licence : [Apache-2.0](LICENSE).
