# Juv

[English](README.md) · **Français**

[![ci](https://github.com/fjjjuv/juv/actions/workflows/ci.yml/badge.svg)](https://github.com/fjjjuv/juv/actions/workflows/ci.yml)

> Un petit langage qui masque le travail complexe et répétitif
> derrière un seul appel — et produit de vraies apps installables
> pour tous les OS.

## Pour tout le monde (sans connaître le code)

Juv repose sur une idée : **une tâche longue, complexe ou répétitive
ailleurs = un seul mot en Juv.**

- Fichiers, JSON, CSV, HTTP, travail parallèle, retries, timeouts,
  cache mémoire — chacun est un appel intégré.
- `juv build` transforme un dossier d'app en **vrai fichier
  installable** : `.exe` (Windows), binaires ELF statiques (Linux
  x86_64 + ARM64), **`.apk` / `.xapk` signés** (Android), `.ipa` (iOS).

Lancer un programme :

```juv
print(http_get("https://api.example.com/meteo")["body"])
```

Une ligne. Zéro plugin, zéro fichier de config, zéro boilerplate.

## Installation — un paquet par OS

**[📦 Toutes les releases & fichiers](https://github.com/fjjjuv/juv/releases)** — clique un paquet pour le télécharger directement.

| OS | Téléchargement (clic = fichier) | Installation |
|---|---|---|
| **Windows** | [**Juv-Setup-0.1.0.exe**](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.1.0.exe) | **assistant GUI** : licence → PATH → IDE, tout coché par défaut |
| **Windows** | [juv.exe](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | autonome — exécute du `.juv` sans rien d'autre |
| **Linux x86_64** | [**juv-0.1.0-linux-x86_64.run**](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.0-linux-x86_64.run) | **installateur auto-extractible** : `sh juv-*.run` → `~/.local/bin` + PATH |
| **Linux ARM64** | [juv-0.1.0-linux-aarch64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.0-linux-aarch64.run) | pareil — Raspberry Pi, serveurs ARM |
| **Debian/Ubuntu** | [juv_0.1.0_amd64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.1.0_amd64.deb) / [_arm64](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.1.0_arm64.deb) | double-clic → **GUI Software** ou `sudo dpkg -i` |
| **macOS** | `Juv-0.1.0.pkg` / `juv-0.1.0-macos-universal.tar.gz` | **.pkg GUI** (universel arm64+x86_64) — produits par la CI release (`macos-14`) |
| **Linux (archives)** | [.tar.gz x86_64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.0-linux-x86_64.tar.gz) / [aarch64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.0-linux-aarch64.tar.gz) / [install.sh](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | `tar -xzf` + `sh install.sh` — style rustup/deno |

Après install : `juv --version`, `juv run fichier.juv`, `juv ide`
(icône+syntaxe dans chaque IDE détecté), `juv update` (self-update).

## Pour les développeurs

```bash
cargo build --release          # produit target/release/juv.exe
juv run examples/calc.juv      # démo calculatrice REPL
juv test tests/golden          # 17 suites golden e2e
juv build windows              # .exe auto-extractible natif
juv build android              # .apk + .xapk signés (SDK auto-installé)
juv build linux                # vrais ELF musl x86_64 + aarch64
juv build ios                  # .ipa + workflow CI de signature
juv ide                        # installe icône+syntaxe .juv dans l'IDE
juv update                     # vérifie les nouvelles versions (--apply installe)
```

Juv ressemble à Python mais ajoute le retour implicite, le `match`
destructurant et un runtime parallèle — le tout avec **zéro
dépendance externe** dans le workspace Rust.

```juv
def calc(line):
    match line.split(" "):
        case [a, "+", b]: float(a) + float(b)
        case _: "usage : a op b"
```

## Tout est inclus — audit honnête d'autonomie

| Besoin | État |
|---|---|
| Exécuter des `.juv` | `juv.exe` seul — rien d'autre à installer |
| `build windows` | `.exe` auto-extractible, zéro outillage |
| `build linux` | cibles musl rustup auto-installées, zéro toolchain externe |

Chaque push est validé par [`ci.yml`](.github/workflows/ci.yml) sur
**windows-latest / ubuntu-latest / macos-latest** (+ windows-gnu) :
`cargo test`, les 3 moteurs d'exécution, 17 golden e2e, `juv build`
natif et cross — voir le badge ci-dessus.
| `build android` | SDK + NDK **+ JDK (Temurin 21) + cible rust** auto-installés dans `~/.juvsdk` — rien à installer à la main |
| `build ios` | `.ipa` non signé en local ; `.ipa` signé via le workflow GitHub `macos` généré — aucun Mac requis |

Aucun autre téléchargement ni manipulation : chaque outil du
pipeline est soit embarqué, soit généré, soit auto-installé.

## Projet

- **~60 300 lignes de Rust**, 7 crates — parseur (`juv_syntax`),
  éval/VM (`juv_eval`), builtins runtime (`juv_rt`), noyau GSP
  (`juv_gsp`), codegen (`juv_cgen`), CLI (`juv_cli`), pont FFI
  (`juv_ffi`). ~520 lignes d'exemples/tests `.juv`.
- **Wiki (guide + dépannage) : [WIKI_FR.md](WIKI_FR.md) ([EN](WIKI.md))**
- Carte complète de la doc : [docs/INDEX_FR.md](docs/INDEX_FR.md)
  ([EN](docs/INDEX.md)) · API : [docs/api/builtins.md](docs/api/builtins.md)
- Support éditeurs (icône, thème, syntaxe) :
  [editors/README.md](editors/README.md)
- Journal des sessions : [JOURNAL.md](JOURNAL.md) · Feuille de route :
  [TRACKING.md](TRACKING.md) · Gouvernance : [GOVERNANCE.md](GOVERNANCE.md)

Règles du dépôt : fichiers ≤150 lignes, zéro dépendance externe,
messages d'erreur en français, commits au nom de `fjjjuv`.
