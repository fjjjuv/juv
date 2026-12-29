<a id="top"></a>

# Wiki Juv — guide complet & dépannage

[English](WIKI.md) · **Français** · [README](README_FR.md) · [Index doc](docs/INDEX_FR.md)

Tout ce qu'il faut pour installer, exécuter, produire des apps,
configurer l'éditeur, changer de langue et résoudre chaque
problème connu — rien d'autre à télécharger, aucun runtime à
installer.

> 🌐 **Site officiel : [juv.exiuslab.com](https://juv.exiuslab.com)** — [fonctionnalités](https://juv.exiuslab.com/fonctionnalites) · [exemples](https://juv.exiuslab.com/exemples) · [installation guidée](https://juv.exiuslab.com/installer) · [docs interactives](https://juv.exiuslab.com/docs) — par [Exius](https://exiuslab.com)

<details>
<summary><b>📑 Sommaire</b> — cliquer pour déplier</summary>

1. [Installer & premier lancement](#1-installer--premier-lancement)
2. [Commandes du quotidien](#2-commandes-du-quotidien)
3. [Langue d'affichage — `juv lang`](#3-langue-daffichage--juv-lang)
4. [Écrire des programmes — antisèche](#4-écrire-des-programmes--antisèche)
5. [Exemples & parcours d'apprentissage](#5-exemples--parcours-dapprentissage)
6. [Produire des apps — `juv build`](#6-produire-des-apps--juv-build)
7. [Interop — ingest & foreign](#7-interop--ingest--foreign)
8. [Inspection & commandes avancées](#8-inspection--commandes-avancées)
9. [Variables d'environnement & fichiers](#9-variables-denvironnement--fichiers)
10. [Garder Juv à jour](#10-garder-juv-à-jour)
11. [Configurer l'éditeur — `juv ide`](#11-configurer-léditeur--juv-ide)
12. [Dépannage](#12-dépannage)
13. [FAQ](#13-faq)
14. [Contribuer & hygiène du dépôt](#14-contribuer--hygiène-du-dépôt)
</details>

## 1. Installer & premier lancement

### 1.1 Paquets — un par OS sur la [page Releases](https://github.com/fjjjuv/juv/releases) — ou la [page d'installation guidée](https://juv.exiuslab.com/installer) du site officiel

| OS | Paquet (téléchargement direct) | Comment |
|---|---|---|
| Windows | [`Juv-Setup-0.2.4.exe`](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.2.4.exe) | assistant GUI — licence → PATH → setup IDE, tout coché par défaut |
| Windows | [`juv.exe`](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | binaire autonome, zéro installation — pose-le où tu veux et lance-le |
| Linux x86_64 | [`juv-0.2.4-linux-x86_64.run`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-x86_64.run) | `sh juv-*.run` → `~/.local/bin` + PATH |
| Linux ARM64 | [`juv-0.2.4-linux-aarch64.run`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-aarch64.run) | pareil — Raspberry Pi, serveurs ARM |
| Debian/Ubuntu x86_64 | [`juv_0.2.4_amd64.deb`](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.4_amd64.deb) | `sudo dpkg -i` → `juv` dans `/usr/local/bin` |
| Debian/Ubuntu ARM64 | [`juv_0.2.4_arm64.deb`](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.4_arm64.deb) | pareil |
| Linux x86_64 (archive) | [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-x86_64.tar.gz) + [`install.sh`](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | `tar -xzf` puis `sh install.sh` — style rustup/deno |
| Linux ARM64 (archive) | [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-aarch64.tar.gz) + [`install.sh`](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | pareil |
| macOS Apple Silicon | [`.pkg`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-arm64.pkg) / [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-arm64.tar.gz) | non signé — clic droit → Ouvrir si Gatekeeper bloque |
| macOS Intel | [`.pkg`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-x86_64.pkg) / [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-x86_64.tar.gz) | pareil — ou build depuis les sources : `cargo build --release` |

`install.sh` pose `juv` dans `~/.local/bin` et écrit le PATH dans
`.profile`/`.bashrc`/`.zshrc` — idempotent, relançable.
Le `.deb` est un vrai paquet (`postinst` lie `/usr/bin/juv`).
L'installateur Inno ajoute `juv` au PATH utilisateur, diffuse
`WM_SETTINGCHANGE`, lance `juv ide` et dépose `examples\`.

**Aucun runtime, aucune dépendance** n'est nécessaire pour exécuter
des programmes `.juv` — le binaire est totalement autonome.

### 1.2 Vérifier & premières commandes

```bash
juv --version
juv run hello.juv            # moteur VM par défaut
juv repl                     # boucle interactive — teste des expressions
juv test tests/golden        # 17 suites golden e2e (dans le dépôt)
juv update                   # vérifie s'il existe une release plus récente
```

### 1.3 Ce que Juv fait tout seul — zéro étape manuelle

| Déclencheur | Juv gère automatiquement |
|---|---|
| installateur Inno | **PATH** utilisateur + broadcast `WM_SETTINGCHANGE`, `juv ide`, `examples\` |
| `install.sh` | détection OS+arch → `~/.local/bin/juv` + lignes PATH (idempotent) |
| `juv ide` | extension dans **chaque IDE détecté** — aucun réglage global touché |
| `juv run` (≤1×/24 h) | vérif version silencieuse → une ligne si plus récent ; flag `~/.juv/update.flag` partagé avec l'IDE |
| `juv build android` | cmdtools + platform + build-tools + NDK + JDK Temurin 21 → `~/.juvsdk` ; `rustup target add aarch64-linux-android` |
| `juv build linux` | `rustup target add` musl x86_64 **+** aarch64 automatiquement |
| `juv test` / `juv run` | chaque run enrichit `<f>.gspdb` — le cristal apprend les signatures réelles, le `run` suivant compile en natif |

### 1.4 Désinstaller

- **Windows** : *Paramètres → Applications* → Juv (le désinstalleur
  appelle aussi `juv ide --remove` pour retirer l'extension IDE).
- **Linux `.run`/`tar.gz`** : supprime `~/.local/bin/juv` et la
  ligne PATH ajoutée à ton profil shell.
- **`.deb`** : `sudo dpkg -r juv`.
- Restes optionnels : `~/.juv/` (config + flag update) et
  `~/.juvsdk/` (toolchain Android/JDK).

## 2. Commandes du quotidien

Les cinq commandes dont un utilisateur a réellement besoin :

| Commande | Ce qu'elle fait |
|---|---|
| `juv run <fichier.juv>` | exécute le programme — VM bytecode par défaut |
| `juv repl` | boucle interactive : tape une expression, vois le résultat |
| `juv test <dossier>` | lance les tests golden d'un dossier |
| `juv update [--apply]` | vérifie (+ télécharge & remplace) la dernière release |
| `juv ide` | installe syntaxe + icône dans chaque IDE détecté |

Flags de `juv run` :

| Flag | Effet |
|---|---|
| `--seq` | force l'évaluation séquentielle (pas de parallélisme) |
| `--par=N` | budget de parallélisme = N slots |
| `--no-vm` | interpréteur tree-walking au lieu de la VM |
| `--opt` | exécute le graphe optimisé |
| `--crystal` / `--no-crystal` | force/désactive la recompilation native du code chaud |
| `--time` | affiche le temps d'exécution |

## 3. Langue d'affichage — `juv lang`

Tous les messages du CLI et **les erreurs runtime** sont en
**anglais par défaut** ; le français est intégralement disponible.

| Moyen | Portée | Exemple |
|---|---|---|
| `juv lang fr` | persistant — écrit `~/.juv/config` | toutes les commandes suivantes |
| `juv lang en` | persistant — retour à l'anglais | — |
| `juv lang` | affiche la langue courante + le chemin du config | `juv lang: fr` |
| variable `JUV_LANG=fr` | un shell / un processus | `JUV_LANG=fr juv run x.juv` |
| `LANG`/`LC_*` | détection de repli | locale `fr_FR` → français |

Priorité : **`JUV_LANG` > `~/.juv/config` (`lang`) > `LANG`/`LC_*`
> anglais**. Le même réglage couvre les erreurs runtime de
`juv_rt` et `juv_eval` :

```bash
$ juv run prog.juv
error: line 0: n_dot: different sizes

$ JUV_LANG=fr juv run prog.juv
erreur: ligne 0: n_dot : tailles différentes
```

Le fichier `~/.juv/config` est en lignes `key = "value"` et survit
aux mises à jour ; `juv lang` affiche son chemin.

## 4. Écrire des programmes — antisèche

```juv
def fib(n):
    if n < 2: n
    else: fib(n-1) + fib(n-2)      # retour implicite — pas de `return`

x = 10                           # une instruction par ligne — pas de `;`
mut count = 0                    # `mut` = variable mutable
l = [1, 2, 3]
d = {"a" = 1}                    # liste + dict (`=` dans les dicts)
for k, v in d: print(k, v)
if "a" in d: print("trouvé")
s = f"fib(10) = {fib(10)}"       # f-strings

class Point:
    def init(self, x, y):
        self.x = x
        self.y = y

match cmd:
    case ["add", a, b]: print(a + b)
    case _: print("?")

try: risque()
except e: print("capturé", e)
finally: print("toujours")

seq [ lent(), print("après") ]   # seq = le SEUL mot-clé d'ordre
                                 # tout le reste peut partir en //
```

Groupes de builtins (référence complète :
[docs/api/builtins_FR.md](docs/api/builtins_FR.md)) :

| Groupe | Builtins |
|---|---|
| Noyau | `print input len range enumerate zip sorted str int float type list` |
| Listes/dicts | `push pop get del at has keys values items` |
| Chaînes | `upper lower split strip replace startswith endswith find count` |
| HOF | `map filter reduce any all sum min max abs reverse join` |
| Fichiers | `read/write`, `basename dirname extname join_path mkdir rm cp mv ls is_dir csv_read csv_write` |
| Système | `run_cmd sh date fmt_time read_stdin now clock sleep` |
| Réseau | `http_get http_post` → `{code, body}` |
| Robustesse | `retry timeout memoize pmap pfilter` |
| Sets | `add discard union inter diff` |
| GPU/tenseurs | famille `n_*`, `gpu_probe gpu_device` |
| Permissions | `has_permission ask_permission` + `wired_open/read/write/close` |
| Hooks cycle de vie | `on_start on_pause on_resume on_usb` |

Tu viens de Python — différences notables :

- **Une instruction par ligne** — `;` est refusé
  (`unexpected character ';'`) ; pas de walrus `:=`. Les
  comparaisons chaînées `1 < x < 10` fonctionnent.
- **Closures** : réassigner une variable capturée exige
  `nonlocal n` (même mot-clé qu'en Python).
- **Classes** : les méthodes prennent `self` explicitement ;
  `super()` et `@staticmethod` sont supportés. Les méthodes de
  protocole ont des noms nus (pas de `__*__`) : `init str len
  contains getitem setitem delitem iter next call neg abs bool
  int float enter exit` (`__repr__` → `str`), surcharges
  d'opérateurs `add sub mul div floordiv mod pow` (+`r*`
  réfléchies), comparaisons `eq ne lt le gt ge`.
- **Littéraux** : `0xFF` `0b1010` `0o17` `1e3` `.5` `5.` sont
  lexés ; `none/true/false` en minuscules ; les échappements
  `\xNN` `\0` `\r` marchent dans les chaînes.
- **Limites connues** : l'héritage multiple `class D(B, C)` est
  refusé (erreur de parse propre — composer à la place) ; `try`
  a `except`/`finally` mais pas de clause `else` ; les f-strings
  ne peuvent pas nicher la même quote dans `{…}`
  (`f"{x {"y"}}"` refusé — autre quote ou variable temporaire) ;
  les entiers sont `i64` — le littéral `-9223372036854775808`
  déborde au lexage, écrire `-9223372036854775807 - 1` ou
  `big(...)` pour le bignum exact ; `sleep` prend des
  **secondes** entières (`sleep(0.01)` refusé).

## 5. Exemples & parcours d'apprentissage

Version guidée sur le [site officiel](https://juv.exiuslab.com/exemples).

`juv run examples/<dossier>/<fichier>.juv` — index + READMEs :
[examples/](examples/).

| Ordre | Projet | Enseigne |
|---|---|---|
| 1 | [`01-premiers-pas/`](examples/01-premiers-pas) | `hello`, `fib`, `calc` REPL, tour `features` |
| 2 | [`03-outil-cli/`](examples/03-outil-cli) | `wordcount` — un vrai outil CLI |
| 3 | [`04-api-client/`](examples/04-api-client) | `api_fetch` — HTTP + JSON + retry |
| 4 | [`06-data-pipeline/`](examples/06-data-pipeline) | ETL CSV — lire/agréger/rapport/écrire |
| 5 | [`05-sitegen/`](examples/05-sitegen) | générateur de site statique `.md` → `.html` |
| 6 | [`02-parallele/`](examples/02-parallele) | `pmap`/`pfilter` — vrai gain parallèle |
| 7 | [`07-meta-langage/`](examples/07-meta-langage) | `mini_calc` — un mini-langage en Juv |
| 8 | [`08-app-manifest/`](examples/08-app-manifest) | `app {}` → paquets via `juv build` |
| 9 | [`09-mediabox/`](examples/09-mediabox) | vraie app Android — navigateur/lecteur WebView piloté depuis le PC |

Couverture du langage entier : [`tests/golden/full.juv`](tests/golden/full.juv)
(résultat identique sur les 3 moteurs). Suite de perfs : [bench/](bench/).

## 6. Produire des apps — `juv build`

`juv build <cible> [dossier]` lit `dossier/app.juv` — un bloc
`app {}` littéral évalué en sandbox (aucun code exécuté) :

```juv
app {
    name = "Ma_Calculette"
    id = "com.juv.calc"
    version = "1.0"
    main = "src/main.juv"
    ui = "native"                          # web | native
    perms = ["reseau", "stockage"]
    wired = ["usb", "serial"]
    lifecycle = ["on_start"]
}
```

| Commande | Produit | Requiert |
|---|---|---|
| `juv build windows` | `.exe` auto-extractible | rien |
| `juv build linux` | ELF musl statique x86_64 **+** aarch64 | cibles rustup musl (ajout auto) |
| `juv build android` | `.apk` + `.xapk` **signés** | JDK + SDK/NDK + cible rust — tout auto → `~/.juvsdk` |
| `juv build ios` | `.ipa` non signé + workflow `juv-ios.yml` généré | `.ipa` signé sur un Mac ou un runner `macos-*` |
| `juv build macos` | abstention nommée | à lancer sur un Mac (SDK Apple) |

- **Les noms de permission sont des noms d'API** (fixes) :
  `stockage`, `reseau`, `notifications`, `serial`, `usb`, `camera`,
  `micro`, `gps`, `gps_background`, `bluetooth`. La forme dict
  `{"camera" = "message"}` définit le texte d'usage iOS/macOS.
- **Android est zero-config** — `perms:`/`wired:` sont optionnels :
  le build scanne les sources (AST) et fusionne ce que le code
  appelle réellement (`ask_permission("camera")`, `wired_open(...)`)
  dans le manifeste. Arg dynamique `ask_permission(v)` → warning
  au build, déclare-le dans `perms:` pour être sûr.
- À l'exécution, `ask_permission` ouvre le **vrai dialogue Android**
  en cours d'app, `http_get`/`http_post` passent par
  `HttpURLConnection` Java (HTTPS/certifs de la plateforme), et
  `ui = "web"` affiche un WebView généré — ton `index.html` bundlé
  sinon une console auto où `print()` défile en direct.
- Le dossier d'app peut vivre **n'importe où** — le workspace juv
  est détecté quand `juv` tourne **depuis un checkout du repo** ;
  depuis le binaire **installé**, définir `JUV_WS=<checkout juv>`
  (les cibles croisées `linux`/`android`/`ios` compilent
  `libjuv` depuis — `juv build windows` n'a besoin de rien).
- Le `juv-ios.yml` généré lance `cargo build -p juv_ffi` — à
  pousser dans un repo **contenant le workspace juv** (ex. un
  fork de `fjjjuv/juv` avec ton dossier d'app dedans), sinon
  vendorer les crates.
- `juv dev` pousse + lance sur l'appareil Android branché en USB
  (`adb` requis), logs filtrés sur le processus.
- Cache incrémental `.juvbuild/` — une source inchangée n'est
  jamais recompilée.

Spec complète :
[docs/architecture/04-packaging-mobile-desktop_FR.md](docs/architecture/04-packaging-mobile-desktop_FR.md).

## 7. Interop — ingest & foreign

Deux portes vers les autres langages — détails dans
[docs/architecture/03-interop_FR.md](docs/architecture/03-interop_FR.md) :

**`foreign`** appelle du code étranger *depuis* Juv :

```juv
foreign "python:math": sqrt(x) -> float
foreign "kernel32.dll": GetTickCount() -> int
foreign "file.wasm": f(a) -> int
```

Préfixes : libs C-ABI (`.dll`/`.so`), `python:`, `node:` (processus
workers vivants), `wasm:` (hôte intégré), `java:`, `dotnet:`,
`ruby:`, `php:`… Marshalling : int/bool/float/str/list/struct-ptr.
Fonctions seulement — une *variable* étrangère (`pi -> float`)
est refusée.

**`juv ingest`** abaisse du *code source* étranger en Juv (X1) :

```bash
juv ingest script.py        # écrit script.juv
juv ingest --run script.py  # abaisse + exécute en une étape
```

Front-ends supportés : Python, JavaScript
(`.js/.ts/.tsx/.mjs/.cjs`), Lua, C, Rust, Julia, R, Elixir.
La couverture est volontairement honnête — appels de modules non
mappés, `with` Python hors `open(...)`, `Promise`/timers/
`require(npm)` JS et réponses `.json()`, metatables/`self` Lua
dans les fonctions, `factorial`/macros Julia, format `{:?}`
Rust, patterns de variantes Rust (`Ok(n) =>`), extensions de
fichier inconnues et annotations de type TypeScript sont
*refusés avec une erreur localisée* plutôt que d'émettre du
juv cassé. `from X import Y` lie les noms connus
(`math.sqrt`→`sqrt` ; un `x.py` frère→`x.y` une fois ingéré
lui aussi — averti sinon) ; `s.join(list)`/`s.format(...)`
sont mappés en `join(list, s)`/`rformat` ; `fn.__name__` n'est
pas refusé à l'ingest — il échoue proprement à l'exécution ;
`juv ingest --strict` transforme aussi les avertissements
d'imports locaux en erreurs.

## 8. Inspection & commandes avancées

Pour les contributeurs et les curieux — chacune montre un étage
interne :

| Commande | Montre |
|---|---|
| `juv lex <fichier>` | le flot de tokens (sortie du lexer) |
| `juv graph <fichier>` | le graphe sémantique dédupliqué (GSP) |
| `juv opt <fichier>` | le graphe après passes d'optimisation |
| `juv poly <fichier>` | IR polyédrique : nids de boucles + dépendances |
| `juv bytecode <fichier>` | le listing d'opcodes VM |
| `juv trace <fichier>` | exécution + traces → `.gspdb` (binaire JUVG2) |
| `juv trace --text <fichier>` | pareil, format JUVG1 lisible |
| `juv trace --vm <fichier>` | trace au niveau VM |
| `juv germe <fichier>` | écrit `<fichier>.juvgerm` — graine portable (I-7) |
| `juv eclore <f.juvgerm>` | éclosion de la graine → cristal par-CPU |
| `juv metrics <fichier>` | exécution + rapport pic RSS/CPU |

## 9. Variables d'environnement & fichiers

| Variable / chemin | Effet |
|---|---|
| `JUV_LANG` | langue d'affichage `en`/`fr` (prime sur le config) |
| `JUV_WS` | force la racine du workspace (internals build/ingest) |
| `JUV_GPU` | `off`, ou liste blanche `vulkan`,`cuda`,`metal`,`opencl` (à virgules) |
| `JUV_GPUDEBUG=1` | affiche la sonde du backend GPU |
| `JUV_AST` / `JUV_VMDUMP` / `JUV_CG_DEBUG` | dumps de debug (dev) |
| `JUV_INGEST_PY` | interpréteur Python alternatif pour les tests ingest |
| `JUV_JAVA_CP` | classpath additionnel pour les appels `java:` |
| `~/.juv/config` | réglages persistants (`lang = "fr"`…) — survit aux MAJ |
| `~/.juv/update.flag` | flag partagé du check 1×/jour (CLI + IDE) |
| `~/.juvsdk/` | SDK/NDK/JDK Android auto-installés + stubs compat musl |
| `<fichier>.gspdb` | graphe persisté + traces apprises (cristal) — supprimable |

## 10. Garder Juv à jour

`juv update` lit `latest.json` depuis un **gist public**
([version en direct](https://gist.github.com/fjjjuv/c4f857b160531867ff54364cb45ce685#file-latest-json)).
Une fois par 24 h, `juv run` vérifie aussi en silence — une ligne
discrète si plus récent, jamais bloquant (cache :
`~/.juv/update.flag`, partagé avec l'extension IDE).

- `juv update --apply` / `juv upgrade` : télécharge `juv.exe` et
  le remplace atomiquement — l'ancien est gardé en `juv.old.exe`
  (rollback en cas d'échec). Sur dépôt privé le téléchargement
  retombe sur ton token git du credential-manager ; sur dépôt
  public c'est anonyme.
- Alternative propre : lancer le nouvel installateur Inno Setup —
  il met à jour sur place (même AppId).
- Checklist release (mainteneur) : bump [Cargo.toml](Cargo.toml) →
  lance [installer/release.sh](installer/release.sh) — builds → tag →
  release → assets → gist → réinstall, tout automatisé.

## 11. Configurer l'éditeur — `juv ide`

```bash
juv ide            # installe icône+syntaxe dans chaque IDE détecté
juv ide --remove   # désinstalle partout + nettoie l'iconTheme hérité
```

Détecte `.vscode`, `.windsurf`, `.devin`, `.cursor`, `.vscodium`,
`.vscode-oss`, `.windsurf-next`. Les fichiers d'extension sont
embarqués dans le binaire — zéro téléchargement. `juv ide`
**n'écrit jamais dans `settings.json`** : l'icône `.juv` vient de
`languages[].icon` et marche avec n'importe quel thème d'icônes.
Pour une icône dédiée dans l'*explorateur*, associe `*.juv` dans
un thème complet (ex. Material Icon Theme).

Dernière étape : `Ctrl+Shift+P` → `Developer: Reload Window`.

Un **bouton ▶ Run** apparaît dans la barre de titre de l'éditeur
sur les `.juv` (et au clic droit dans l'explorateur) : sauvegarde
+ lance `juv run <fichier>` dans un terminal intégré. Id de
commande : `juv.run`. L'extension vérifie aussi les MAJ de Juv
une fois par jour via le flag partagé et peut lancer
`juv update --apply` elle-même.

## 12. Dépannage

Version interactive avec recherche : [juv.exiuslab.com/docs](https://juv.exiuslab.com/docs).

| Symptôme | Cause | Solution |
|---|---|---|
| `unreadable — app.juv requis` | pas dans un dossier d'app | `cd` dans le dossier contenant `app.juv` |
| `manifeste: '=' attendu` | syntaxe du manifeste | `name = "x"` (avec `=`), pas `name "x"` |
| `unexpected character ';'` | `;` n'est pas un séparateur | une instruction par ligne (style Python) |
| `cargo could not find Cargo.toml` | build depuis un dossier d'app | workspace auto-détecté désormais — sinon `JUV_WS` |
| erreurs en anglais, tu veux le français | langue par défaut | `juv lang fr` ou `JUV_LANG=fr` |
| `unknown permission 'x'` | faute de frappe dans `perms`/`wired` | noms valides : `stockage reseau notifications serial usb camera micro gps gps_background bluetooth` |
| `adb` introuvable (`juv dev`) | platform-tools absents | `~/.juvsdk` les installe via sdkmanager |
| erreur `libcurl`/`wininet` sur `http_*` | backend HTTP absent | Linux : installe libcurl ; Windows : intégré |
| GPU ignoré / mauvais backend | sélection env | `JUV_GPU=vulkan` (ou `off`) ; `JUV_GPUDEBUG=1` montre la sonde |
| `Accès refusé` au rebuild | ancien `juv.exe` encore lancé | `taskkill //PID <pid> //F` (Windows) |
| pas d'icône `.juv` dans l'IDE | extension non installée | `juv ide` + Reload Window ; icône explorateur → association `*.juv` dans un thème d'icônes |
| `juv update` ne télécharge pas | dépôt privé, pas de token | dépôt public → anonyme marche ; sinon token `git credential` requis |
| `.ipa` non signé | `codesign`/Xcode absents | normal — lance le workflow `juv-ios.yml` généré sur un runner `macos-*` |
| `update.flag` périmé → pas de check | throttle 24 h | supprime `~/.juv/update.flag` |
| linker NDK `.cmd` échoue | espaces dans le chemin | corrigé — `clang.exe` + `--target=` directement |
| javac `cannot find symbol Manifest` | import de permission | corrigé — `android.Manifest.permission.*` qualifié |
| d8 `class file version 65` | JDK21 émet du v65 | corrigé — javac tourne en `--release 11` |
| `.ipa` illisible | en-tête central ZIP mauvais | corrigé dans `zipw` |
| lien musl : `lld`/`-ldl` absents | trous self-contained | corrigé — `rust-lld` rustup + archives stub dans `~/.juvsdk/compat` |
| stack overflow en récursion profonde | limite native | le garde de profondeur Juv tire avant — augmente `--par` seq ou restructure ; signale si crash au lieu d'une erreur propre |
| `invalid integer` sur `-9223372036854775808` | `9223372036854775808` déborde `i64` au lexage | écrire `-9223372036854775807 - 1`, ou `big(...)` pour le bignum exact |
| `/tmp/…` résolu en `C:\tmp` | chemin POSIX absolu sous Windows = **racine du disque**, pas le `/tmp` MSYS | `join_path`, chemins relatifs ou `env_var("TEMP")` |
| wasm refusé : `Tag section must appear before Global` | ordre des sections d'exceptions plus strict que le spec | réordonner les sections ou retirer `try_table` — support complet suivi |
| `try`/`except`/`else:` refusé | `try..else` n'existe pas en juv | garder `try`/`except`/`finally` ; le chemin succès dans le `try` ou derrière un flag |
| `class A(B, C)` refusé | héritage simple uniquement | une seule base ou composer |
| `sleep attend int` sur `sleep(0.01)` | `sleep(n)` prend des **secondes** entières | pas de sleep sous-seconde (v0) — restructurer ou boucle courte |
| `retry` ne fait pas ce qu'on attend | signature `retry(f, n[, delay_ms])` — fonction d'abord, délai en **ms** | `retry(f, 3, 500)` |
| `build android`/`linux` s'abstient | les builds croisés exigent le **workspace** juv, pas seulement le binaire | `JUV_WS=<chemin du repo juv>` ou lancer depuis un clone |
| `juv-ios.yml` échoue sur le runner | le workflow généré suppose le workspace juv sur `macos-*` | y cloner le repo juv ou poser `JUV_WS` |
| les clés de dict sortent triées, pas dans l'ordre d'écriture | les dicts juv itèrent par **clé triée** (BTreeMap), pas ordre d'insertion | code indépendant de l'ordre, ou liste `[(k, v)]` pour garder l'insertion |

## 13. FAQ

**Le dépôt est-il public ?** Les releases + le gist `latest.json`
sont accessibles publiquement ; l'updater n'a besoin d'aucun
compte sur un dépôt public.

**Où Juv écrit-il des fichiers ?** `~/.juv/` (config + flag),
`~/.juvsdk/` (toolchains), `<fichier>.gspdb` à côté des sources,
`.juvbuild/` dans les dossiers d'app. Rien d'autre n'est écrit.

**Vraiment zéro dépendance ?** Oui — un binaire statique ; le
workspace Rust n'a aucune crate externe ; les outils système
(adb, javac) ne sont invoqués que pour builder leur OS.

**Pourquoi `=` et pas `:` dans les dicts ?** Juv a choisi
`{"a" = 1}` — syntaxe documentée, voir [tests/golden/full.juv](tests/golden/full.juv).

**Binaire macOS ?** Build depuis les sources — le SDK Apple est
requis pour le link ; aucun cross-build n'existe.

**Le parallélisme — je le contrôle ?** Tout ce qui est indépendant
part en parallèle dans `PAR_BUDGET` (2×cœurs) ; `seq` est le seul
mot-clé d'ordre ; `--seq` désactive tout.

**Résultats différents interpréteur vs VM ?** C'est un bug — les
tests golden exigent une sortie identique sur tous les moteurs ;
signale-le.

## 14. Contribuer & hygiène du dépôt

- Fichiers ≤150 lignes · zéro dépendance externe · commits au nom
  de `fjjjuv` uniquement.
- Chaque feature : test unitaire + golden + stress —
  `cargo test --workspace` + `juv test` [tests/golden](tests/golden) (17/17).
- Workflow : [GOVERNANCE.md](GOVERNANCE.md) ·
  [CONTRIBUTING_FR.md](CONTRIBUTING_FR.md) · issues/PRs bienvenues ;
  les PRs sont vérifiées par le [workflow Danger](.github/workflows/danger.yml)
  (taille des fichiers, tests, miroirs doc `_FR`).
- Docs : anglais canonique, miroirs `*_FR.md` —
  [docs/INDEX_FR.md](docs/INDEX_FR.md).

<p align="right"><a href="#top">⌃ haut de page</a></p>
