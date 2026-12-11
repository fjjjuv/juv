# Wiki Juv — guide complet & dépannage

[English](WIKI.md) · **Français** · [README](README_FR.md) · [Index des docs](docs/INDEX_FR.md)

Tout ce qu'il faut pour installer, exécuter, produire des apps,
configurer l'éditeur et réparer chaque souci connu — rien d'autre
à télécharger.

---

## 1. Installation & exécution

Un installateur par OS — tous dans Releases :

| OS | Paquet | Comment |
|---|---|---|
| Windows | `Juv-Setup-0.1.3.exe` | assistant GUI (licence → PATH → IDE) |
| Windows | `juv.exe` | binaire autonome, zéro install |
| Linux | `juv-0.1.3-linux-x86_64.tar.gz` / `-aarch64` | `tar -xzf` + `sh install.sh` |
| Debian/Ubuntu | `juv_0.1.3_amd64.deb` / `_arm64.deb` | `sudo dpkg -i` → `juv` dans `/usr/local/bin` |
| macOS | `juv-0.1.3-macos-universal.tar.gz` + `Juv-0.1.3.pkg` | produits par `juv-release.yml` sur runner macos-14 (pkgbuild/lipo = outils macOS) |

`install.sh` = installateur POSIX universel (Linux+macOS) : pose
`juv` dans `~/.local/bin` et écrit le PATH dans `.profile`/`.bashrc`/
`.zshrc` — comme rustup/deno. Le `.deb` est un vrai paquet
(`postinst` lie `/usr/bin/juv`). Le workflow
`.github/workflows/juv-release.yml` fabrique les paquets linux+macos
au push de tag / à la main et upload tous les assets.

**Aucun runtime, aucune dépendance** pour exécuter des `.juv`.
Recompiler l'installateur Windows : `ISCC.exe installer/juv.iss` →
`dist/` ; le `.deb` : `sh installer/mk_deb.sh <juv> amd64` (marche
sous Windows — `ar`+`tar`).

```bash
juv run fichier.juv        # moteur VM par défaut
juv run --seq fichier.juv  # moteur séquentiel
juv run --no-vm fichier.juv # moteur tree-walk
juv repl                   # boucle interactive
juv test tests/golden      # 17 suites golden
juv update                 # vérifie si une release plus récente existe
juv update --apply         # télécharge et remplace juv.exe en place
```

### Ce que Juv fait tout seul — zéro étape manuelle

| Déclencheur | Juv s'occupe de tout |
|---|---|
| Installateur Inno | ajoute au **PATH** utilisateur + broadcast `WM_SETTINGCHANGE`, lance `juv ide`, pose `examples\` |
| `install.sh` | détecte OS + arch → `~/.local/bin/juv` + ligne PATH dans `.profile`/`.bashrc`/`.zshrc` (idempotent) |
| `juv ide` | pose l'extension dans **chaque IDE détecté** (Devin/VS Code/Windsurf/Cursor/VSCodium) **sans toucher à aucun réglage global** — `juv ide --remove` la désinstalle **et** retire le reliquat `"workbench.iconTheme": "juv-icons"` des anciennes versions |
| `juv run` (≤1×/24 h) | check de version silencieux via le gist public → une ligne jaune si plus récent ; flag `~/.juv/update.flag` partagé avec l'extension IDE |
| `juv build android` | cmdtools + platform + build-tools + NDK → `~/.juvsdk` ; **JDK Temurin 21** → `~/.juvsdk/jdk` ; `rustup target add aarch64-linux-android` |
| `juv build linux` | `rustup target add` musl x86_64 **+** aarch64 auto |
| `juv test` | chaque passage enrichit `<f>.gspdb` — le cristal apprend les signatures réelles, le `run` suivant compile en natif |

### Garder Juv à jour

`juv update` lit `latest.json` depuis un **gist public** (le dépôt
reste privé — seule la bannière de version est publique). Une fois par
24 h, `juv run` vérifie aussi silencieusement et affiche une ligne
discrète si une release est plus récente — jamais bloquant
(cache : `~/.juv/update.flag`).

- `juv update --apply` télécharge le nouveau `juv.exe` et remplace le
  binaire en place de façon atomique (l'ancien reste `juv.old.exe`,
  retour arrière en cas d'échec). Sur dépôt privé, le téléchargement
  s'authentifie avec le token de ton credential-manager git.
- Réinstallation propre préférée ? L'installateur Inno Setup de la
  nouvelle version met à jour en place (même AppId).

## 2. Éditeur — `juv ide`

```bash
juv ide        # installe icône+syntaxe dans chaque IDE détecté
```

Détecte `.vscode`, `.windsurf`, `.devin`, `.cursor`, `.vscodium`,
`.vscode-oss`, `.windsurf-next` — les fichiers de l'extension sont
embarqués dans le binaire, zéro téléchargement. `juv ide`
**n'écrit jamais dans `settings.json`** — l'icône `.juv` vient de
`languages[].icon` et fonctionne avec n'importe quel thème
d'icônes ; `juv ide --remove` désinstalle partout **et** retire
un reliquat `"workbench.iconTheme": "juv-icons"` (le
désinstalleur Inno l'appelle aussi). Pour une icône dédiée dans
l'explorateur, associer `*.juv` dans un thème complet — ex.
Material Icon Theme :

```json
"material-icon-theme.files.associations": {
  "*.juv": "../../icons/juv-icon.svg"
}
```

Une seule étape restante :

`Ctrl+Shift+P` → `Developer: Reload Window`

Un **bouton ▶ Run** apparaît dans la barre d'éditeur sur tout `.juv`
(et dans le clic droit de l'explorateur) — un clic sauvegarde et
lance `juv run <fichier>` dans un terminal intégré, comme
l'extension Python. Id de commande : `juv.run`.

L'extension vérifie aussi les mises à jour **une fois par jour** à
l'ouverture d'un `.juv` — même flag partagé `~/.juv/update.flag` que
le CLI : un check par jour sert aux deux. Si une release est plus
récente, elle propose « Mettre à jour » → lance `juv update --apply`
dans un terminal (ou ouvre la page de release si `juv` n'est pas
sur le PATH).

## 3. Produire des apps — `juv build <cible>`

Un `app.juv` dans le dossier de l'app (syntaxe : `clé = valeur`) :

```juv
app {
    name = "Ma_Calculette"
    id = "com.juv.calc"
    version = "1.0"
    main = "src/main.juv"
    ui = "native"
    perms = ["network", "storage"]
}
```

| Commande | Produit | Requiert |
|---|---|---|
| `juv build windows` | `.exe` auto-extractible | rien |
| `juv build linux` | ELF musl x86_64 **+** aarch64 | cibles musl rustup |
| `juv build android` | `.apk` **+** `.xapk` signés | JDK (Temurin 21) + SDK/NDK + cible rust tout auto → `~/.juvsdk` |
| `juv build ios` | `.ipa` non signé + workflow CI | `.ipa` signé via runner GitHub `macos-14` gratuit |

L'app peut vivre dans **n'importe quel dossier** — le workspace juv
est auto-détecté depuis l'emplacement du binaire (surcharge : env
`JUV_WS`).

## 4. Aide-mémoire du langage

`def f(x):` · `mut x` · `lambda x: expr` · retour implicite ·
`match x: case [a,"+",b]:` · `try:/except e:/finally:` · `raise` ·
f-strings `f"{expr}"` · `class P: def init(self,...)` ·
`x in d`, `len(x)`, `for k,v in d:`

Builtins DX (1 appel = 1 tâche masquée) : `basename dirname extname
join_path mkdir rm cp mv ls is_dir csv_read csv_write` ·
`pmap pfilter retry timeout memoize` · `run_cmd sh date fmt_time
read_stdin` · `http_get http_post` · `jparse jstr` ·
`has_permission ask_permission` · `wired_open/read/write/close` ·
hooks `on_start on_pause on_resume on_usb`.

## 5. Dépannage — chaque souci connu + solution

| Symptôme | Cause | Solution |
|---|---|---|
| `illisible — app.juv requis` | mauvais dossier | cd dans le dossier contenant `app.juv` |
| `manifeste: '=' attendu` | syntaxe du manifeste | `name = "x"` (avec `=`), pas `name "x"` |
| `cargo could not find Cargo.toml` | build lancé hors du repo | corrigé — workspace auto-détecté ; sinon `JUV_WS` |
| linker NDK `.cmd` échoue | espaces dans le chemin | corrigé — `clang.exe` + `--target=` direct |
| javac : `cannot find symbol Manifest` | import manquant | corrigé — `android.Manifest.permission.*` qualifié |
| d8 : `class file version 65` | JDK21 sort v65 | corrigé — javac `--release 11` |
| `aapt add` n'ouvre pas l'apk | chemin relatif + cwd | corrigé — apk passé par file_name (cwd=jb) |
| `.ipa` illisible | en-tête ZIP central faux | corrigé dans `zipw` (3×u16+u32) |
| aarch64 échoue `*const i8` | `c_char` diffère | corrigé — `c_char` unifié |
| `Accès refusé` au rebuild | ancien `juv.exe` en cours | `taskkill //PID <pid> //F` |
| lien musl : `lld` absent | mauvais binaire | corrigé — `rust-lld` de rustup |
| lien musl : `-ldl` manquant | libdl.a absente | corrigé — archives vides `!<arch>` dans `~/.juvsdk/compat` |
| Pas d'icône `.juv` dans l'IDE | extension non installée | `juv ide` + Reload Window (icône via `languages.icon`) ; explorateur → associer `*.juv` dans son thème d'icônes |
| `.ipa` non signé | `codesign`/Xcode absents | prévu — lancer le workflow `juv-ios.yml` généré |
| clash `sdkmanager` | deux installs parallèles | corrigé — install séquentielle dans `~/.juvsdk` |
| `juv dev` inerte | `adb` absent | installer platform-tools (sdkmanager le peut) |

## 6. Hygiène du dépôt

Fichiers ≤150 lignes (scindés au-delà) · zéro dépendance externe ·
messages d'erreur en français · commits uniquement `fjjjuv` · tests :
`cargo test --workspace` + `juv test tests/golden` (17/17 dont
`full.juv` couvrant tout le langage, identique sur 3 moteurs).
