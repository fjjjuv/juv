<a id="top"></a>

# Juv

[English](README.md) · **Français**

> **Simple à écrire comme Python, natif C à l'exécution** — et il
> importe votre code Python, JavaScript, C ou Rust existant au lieu
> de le remplacer. `juv build` transforme un dossier en vraies apps
> installables pour Windows, Linux, Android, iOS et macOS. À prendre
> en main en un après-midi ; la puissance suit : graphes causaux,
> tenseurs, GPU et recompilation native.

[![ci](https://github.com/fjjjuv/juv/actions/workflows/ci.yml/badge.svg)](https://github.com/fjjjuv/juv/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![core](https://img.shields.io/badge/core-Rust-orange)
![deps](https://img.shields.io/badge/deps-0-brightgreen)

> 🌐 **Site officiel : [juv.exiuslab.com](https://juv.exiuslab.com)** — documentation interactive avec recherche, exemples guidés et téléchargements · un projet [Exius](https://exiuslab.com)

<details>
<summary><b>📑 Sommaire</b> — cliquer pour déplier · débutant → <b>Pour tous</b> · développeur → <b>Pour les développeurs</b></summary>

**Partie 1 — Pour tous**

- [Juv, c'est quoi ? En mots simples](#juv-cest-quoi--en-mots-simples)
- [Installer](#installer)
- [Ton premier programme](#ton-premier-programme)
- [Exemples à explorer](#exemples-à-explorer)

**Partie 2 — Pour les développeurs**

- [Pourquoi Juv](#pourquoi-juv)
- [Tout est inclus](#tout-est-inclus)
- [De vraies apps — `juv build`](#de-vraies-apps--juv-build)
- [Sous le capot](#sous-le-capot)
- [Développer](#développer)
- [Documentation](#documentation)
- [Communauté](#communauté)
- [Projet](#projet)
</details>

## Pour tous

*Aucune expérience en programmation requise — cette partie explique
tout en mots simples.*

### Juv, c'est quoi ? En mots simples

Juv est un **langage de programmation** — une notation texte pour
dire à l'ordinateur quoi faire — plus l'outil qui l'exécute. On
écrit un petit fichier texte, une instruction par ligne, dans une
syntaxe proche de Python (la notation la plus lisible et répandue),
puis on le lance avec une seule commande : `juv run`.

Trois choses le distinguent :

1. **Il est rapide.** Les langages faciles d'accès sont en général
   lents. Juv peut compiler le même fichier en code natif — ≈×150
   plus vite mesuré que son interpréteur sur un test de calcul.
2. **Il fonctionne avec l'existant.** Du code Python, JavaScript,
   C ou Rust déjà écrit peut être utilisé directement, sans
   réécriture.
3. **Il produit de vraies applications.** Une seule commande —
   `juv build` — transforme un dossier de projet en application
   installable pour Windows, Linux, Android, iOS ou macOS, sans
   configuration supplémentaire.

Aucune base en programmation n'est requise pour l'essayer : le
dossier `examples/` commence par `01-premiers-pas/`, de courts
fichiers pensés pour être lus, lancés et modifiés en quelques
minutes.

### Installer

📥 Tu préfères une installation guidée ? Tout est sur le **[site officiel](https://juv.exiuslab.com/installer)** — une page par OS.

**[📦 Releases](https://github.com/fjjjuv/juv/releases)** — un
paquet par OS, clique pour télécharger :

| OS | Paquet | Installation |
|---|---|---|
| Windows | [Juv-Setup-0.2.3.exe](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.2.3.exe) | assistant GUI : licence → PATH → IDE |
| Windows | [juv.exe](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | autonome — exécute du `.juv` sans rien d'autre |
| Linux x86_64 | [juv-0.2.3-linux-x86_64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-x86_64.run) | `sh juv-*.run` → `~/.local/bin` + PATH |
| Linux ARM64 | [juv-0.2.3-linux-aarch64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-aarch64.run) | pareil — Raspberry Pi, serveurs ARM |
| Debian/Ubuntu | [amd64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.3_amd64.deb) / [arm64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.3_arm64.deb) | double-clic → Software, ou `sudo dpkg -i` |
| macOS Apple Silicon | [.pkg](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-arm64.pkg) | double-clic → installe dans `/usr/local/bin` (non signé — clic droit → Ouvrir si macOS bloque ; [tar.gz](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-arm64.tar.gz) aussi dispo) |
| macOS Intel | [.pkg](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-x86_64.pkg) | pareil — ou build depuis les sources : `cargo build --release` ([tar.gz](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-x86_64.tar.gz)) |
| Linux (archives) | [.tar.gz x86_64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-x86_64.tar.gz) / [.tar.gz ARM64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-aarch64.tar.gz) / [install.sh](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | style rustup/deno |
| Homebrew (macOS/Linux) | `brew tap fjjjuv/juv && brew install juv` | [fjjjuv/homebrew-juv](https://github.com/fjjjuv/homebrew-juv) — installe dans le préfixe brew, `brew upgrade` pour les maj |

> 🔧 Mainteneurs : sortie de version ? Voir [RELEASING_FR.md](RELEASING_FR.md) — site, liens du README, `juv update` et Homebrew se mettent à jour tout seuls depuis les assets de la release.

Sous Windows, l'assistant fait tout pour toi (il ajoute `juv` au
PATH et configure ton éditeur). Sous Linux/macOS, une seule
commande dans le terminal suffit. Vérifie ensuite que ça marche :

```bash
juv --version
```

### Ton premier programme

Crée un fichier `hello.juv` contenant cette unique ligne :

```juv
print("hello, juv")
```

Puis, dans un terminal ouvert dans ce dossier :

```bash
juv run hello.juv
```

Ça affiche `hello, juv`. `print` affiche du texte à l'écran — c'est
l'ensemble du fonctionnement : **écrire un fichier → `juv run` →
voir le résultat**.

Quelques autres commandes utiles :

```bash
juv test tests/golden  # lance les suites de tests intégrées
juv build windows      # transforme un dossier d'app → vrai .exe
juv ide                # ajoute la coloration Juv à ton éditeur
juv update             # vérifie les nouveautés (--apply installe)
juv lang fr            # passe les messages d'erreur en français
```

### Exemples à explorer

Neuf mini-projets documentés — `juv run examples/<dossier>/<fichier>.juv`
(index + README par projet : [examples/](examples/) — visite guidée : [juv.exiuslab.com/exemples](https://juv.exiuslab.com/exemples)) :

| Projet | Ce qu'il fait |
|---|---|
| [`01-premiers-pas/`](examples/01-premiers-pas/) | premiers pas — `hello`, `fib`, `calc` REPL, tour `features` |
| [`02-parallele/`](examples/02-parallele/) | `pmap`/`pfilter` — vrai gain de vitesse en parallèle |
| [`03-outil-cli/`](examples/03-outil-cli/) | `wordcount` — un vrai outil en ligne de commande |
| [`04-api-client/`](examples/04-api-client/) | `api_fetch` — récupérer des données d'une API web |
| [`05-sitegen/`](examples/05-sitegen/) | transforme des notes `.md` en site `.html` statique |
| [`06-data-pipeline/`](examples/06-data-pipeline/) | traitement CSV — lire/agréger/rapport/écrire |
| [`07-meta-langage/`](examples/07-meta-langage/) | `mini_calc` — un mini-langage écrit en Juv |
| [`08-app-manifest/`](examples/08-app-manifest/) | `app {}` → paquets natifs via `juv build` |
| [`09-mediabox/`](examples/09-mediabox/) | vraie app Android — navigateur/lecteur WebView piloté depuis le PC |

<p align="right"><a href="#top">⌃ haut de page</a></p>

## Pour les développeurs

*Cette partie suppose une familiarité avec les concepts de
programmation.*

### Pourquoi Juv

Juv est un langage de programmation **et** une toolchain. L'idée :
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
- **Zéro dépendance externe** — tout le workspace tient en ~67k
  lignes de Rust sur 637 fichiers, Apache-2.0, messages d'erreur
  en anglais par défaut (français via `juv lang fr` ou `JUV_LANG=fr`).
- **Polyglotte par construction** — `juv ingest` abaisse Python,
  JS, Lua, C, Rust, Julia, R et Elixir dans
  le même graphe causal ; `foreign` appelle le C directement. Pas de
  jardin clos, pas de dépendance à un gestionnaire de paquets.
- **Deux publics, un langage** — `examples/01-premiers-pas/` met un
  débutant en route en quelques minutes ; le même runtime expose
  aux utilisateurs avancés graphes causaux, tenseurs n-dim,
  dispatch GPU automatique et recompilation native `.gspdb`.

### Tout est inclus

Les 90 % rébarbatifs des vrais programmes tiennent en un appel :

| Domaine | Builtins |
|---|---|
| Fichiers & chemins | lecture/écriture, `basename`/`dirname`/`join_path`/`mkdir`/`rm`/`cp`/`mv`/`ls` (glob), `is_dir`, `csv_read`/`csv_write` |
| Réseau | `http_get`/`http_post` → `{code, body}` via la pile TLS de l'OS |
| Robustesse | `retry`, `timeout`, `memoize`, `pmap`/`pfilter` (ordonné, pool de threads) |
| Temps & système | `now`/`date`/`fmt_time`, `sleep`, `run_cmd`/`sh` → `{out, err, code}` |
| Textes & données | `split`/`strip`/`replace`, `map`/`filter`/`reduce`, sets, dicts |
| Calcul | tenseurs n-dim (`n_*`), **GPU auto** (Vulkan→CUDA→Metal→OpenCL, fallback CPU), bignum exact, mémoire partagée `shm_*` zéro-copie |
| Interop | `foreign` C + callbacks, ponts Python/Node, hôte wasm maison + Component Model |

### De vraies apps — `juv build`

Un manifeste `app {}` plus tes fichiers `.juv` devient un
artefact installable — aucune toolchain à installer à la main :

| Cible | Résultat |
|---|---|
| Windows | `.exe` auto-extractible (installateur GUI disponible) |
| Linux x86_64 / ARM64 | binaires ELF statiques musl |
| Android | **`.apk` + `.xapk` signés** — javac→d8→aapt→zipalign→apksigner ; SDK/NDK/JDK auto-installés dans `~/.juvsdk` |
| iOS | `.ipa` — non signé en local, signé via le workflow GitHub `macos` généré (ou n'importe quel Mac) |
| macOS | `.app` + `tar.gz` — lance `juv build` sur un Mac (SDK Apple) |

Chaque outil du pipeline est embarqué, généré ou auto-installé :
cibles musl via rustup pour Linux, `~/.juvsdk` pour Android.
Rien à télécharger, rien à configurer — sauf les cibles croisées
(`linux`, `android`, `ios`) qui compilent `libjuv` depuis un
workspace juv : détecté quand `juv` tourne depuis un checkout
du repo, **définir `JUV_WS=<checkout juv>` depuis le binaire
installé**. `juv build windows` n'a besoin de rien.

### Sous le capot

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
| `juv_setup` | installateur GUI Windows (embarque `juv.exe`) |

Et des front-ends : `juv ingest` abaisse du code étranger (Python,
JS, Lua, C, Rust, Julia, R, Elixir…) dans le même GSP —
l'interopérabilité par construction, pas par binding.

La couverture d'ingest est volontairement honnête : les appels
stdlib mappés sont traduits (`os`/`math`/`json`/`sys`, `fs`/`path`
de Node, `string`/`math`/`table` de Lua, vectorisation R…), les
idiomes courants sont supportés (avertissements async→sync,
`require`, fonctions flèches, fonctions anonymes, tuples nommés),
et tout le reste échoue avec une erreur *localisée*
(`fichier : ligne` + extrait du source) plutôt que d'émettre du
juv cassé. Les paquets npm et les appels de modules non mappés
sont refusés ; `juv ingest --strict` transforme aussi les
avertissements d'imports locaux en erreurs.

| Front-end | Traduit | Refusé avec erreur localisée |
|---|---|---|
| Python | appels courants `os/math/json/sys`, `except E as e`, `with open(f)` (lecture), compréhensions liste/dict/set + genexp en argument, dunders `__*__` → noms de protocole juv (`init`, `str`, `len`, `add`, `eq`…), `super()`, `@staticmethod`, littéraux sci/hex/bin/oct, `None/True/False`, walrus `:=`, méthodes de liste Python (`append`, `pop(i)`, `count`…) | `with` hors `open`, `open` en écriture, attributs/appels de modules non mappés (les `__*__` non mappés restent verbatim → erreur propre au run) |
| JS + TS | fonctions, classes (+`static` → `@staticmethod`), flèches, `for-of`, spread, gabarits, `require`, `Math`/`console`, `fetch(url)` ; accepte `.js .ts .tsx .mjs .cjs` | `Promise`, timers, `.then/.catch/.finally`, `fetch` + options, paquets npm, annotations de type TS |
| Rust | shim `r*` dont `rformat` (`{:.N}` = décimales Rust) | patterns de variantes (`Ok(n) =>`), `{:?}` |
| C, Lua, Julia, R, Elixir | appels stdlib mappés + idiomes courants | appels non mappés → erreur localisée |

### Développer

```bash
cargo build --release     # produit target/release/juv(.exe)
cargo test --workspace    # tous les tests
juv run examples/01-premiers-pas/calc.juv # essaie
juv test tests/golden     # golden e2e
```

Règles de la maison : fichiers ≤150 lignes, zéro dépendance
externe, messages d'erreur en anglais par défaut (`juv lang fr`
pour le français), chaque feature livrée avec tests unitaires +
golden + stress. Voir [GOVERNANCE.md](GOVERNANCE.md) pour le
workflow.

### Documentation

- **[🌐 juv.exiuslab.com](https://juv.exiuslab.com)** — site officiel : [fonctionnalités](https://juv.exiuslab.com/fonctionnalites) · [exemples](https://juv.exiuslab.com/exemples) · [installation](https://juv.exiuslab.com/installer) · [docs](https://juv.exiuslab.com/docs) — interactif, recherche, FR/EN
- **[WIKI_FR.md](WIKI_FR.md)** / [WIKI.md](WIKI.md) — guide complet + dépannage
- **[docs/INDEX_FR.md](docs/INDEX_FR.md)** — carte complète de la doc
- [docs/api/builtins_FR.md](docs/api/builtins_FR.md) — référence des builtins
- [docs/architecture/](docs/architecture/) — vision, GSP, modèle causal, interop, packaging
- [docs/tmad/SPEC_FR.md](docs/tmad/SPEC_FR.md) — spec du langage
- [editors/README.md](editors/README.md) — setup IDE (`juv ide`)
- [TRACKING.md](TRACKING.md) — feuille de route & notes d'étapes

### Communauté

**Contributions bienvenues — tout coup de main est le bienvenu,
même le plus petit** (une coquille, une doc traduite, un nouvel
exemple). Viens dire bonjour dans les
[issues](https://github.com/fjjjuv/juv/issues) ou ouvre une PR —
vois [CONTRIBUTING_FR.md](CONTRIBUTING_FR.md) pour les règles de
la maison.

- [Code de conduite](CODE_OF_CONDUCT_FR.md) · [Contribuer](CONTRIBUTING_FR.md) · [Sécurité](SECURITY_FR.md)
- [GOVERNANCE.md](GOVERNANCE.md) — vision + règles de décision

### Projet

- **~67 000 lignes de Rust** dans 637 fichiers, 8 crates — parseur,
  évaluateur/VM, builtins runtime, noyau GSP, codegen C, CLI,
  pont FFI — plus ~1 000 lignes d'exemples et tests `.juv`.
- Chaque push est validé par la CI sur windows/ubuntu/macos
  (+ windows-gnu) : `cargo test`, 3 moteurs d'exécution, 17 golden
  e2e, `juv build` natif et cross.
- Règles du dépôt : fichiers ≤150 lignes, zéro dépendance externe,
  commits au nom de `fjjjuv`. Licence : [Apache-2.0](LICENSE).

<p align="right"><a href="#top">⌃ haut de page</a></p>
