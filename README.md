# Juv

**[Français](README_FR.md)** · English

> A small programming language that hides complex, repetitive work
> behind single calls — and ships real, installable apps for every OS.

![Rust](https://img.shields.io/badge/core-Rust-orange)
[![ci](https://github.com/fjjjuv/juv/actions/workflows/ci.yml/badge.svg)](https://github.com/fjjjuv/juv/actions/workflows/ci.yml)
![Deps](https://img.shields.io/badge/deps-0-brightgreen)
![Targets](https://img.shields.io/badge/targets-Windows%20%C2%B7%20Linux%20%C2%B7%20Android%20%C2%B7%20iOS-blue)

## For everyone (no code knowledge needed)

Juv is a language designed around one idea: **a task that is long,
complex or repetitive elsewhere should be one word in Juv.**

- Read/write files, JSON, CSV, HTTP calls, parallel work, retries,
  timeouts, caching — each is a single built-in call.
- `juv build` turns an app folder into a **real installable file**:
  `.exe` (Windows), static ELF binaries (Linux x86_64 + ARM64),
  **signed `.apk` / `.xapk`** (Android), `.ipa` (iOS).

Just run a program:

```juv
print(http_get("https://api.example.com/weather")["body"])
```

One line. No plugins, no config files, no boilerplate.

## Install — one package per OS

| OS | Package (Releases page) | Install |
|---|---|---|
| **Windows** | `Juv-Setup-0.1.0.exe` | GUI wizard: license → PATH → IDE setup, all checked by default |
| **Windows** | `juv.exe` | standalone — run `.juv` with nothing else |
| **Linux** | `juv-0.1.0-linux-x86_64.tar.gz` / `-aarch64` | `tar -xzf` then `sh install.sh` → `~/.local/bin` + PATH |
| **Debian/Ubuntu** | `juv_0.1.0_amd64.deb` / `_arm64.deb` | `sudo dpkg -i` → `juv` in `/usr/local/bin` |
| **macOS** | `Juv-0.1.0.pkg` / `juv-0.1.0-macos-universal.tar.gz` | `.pkg` (universal arm64+x86_64) or `install.sh` — built by the release CI (`macos-14`) |
| **any POSIX** | `install.sh` | universal installer — rustup/deno style |

After install: `juv --version`, `juv run file.juv`, `juv ide`
(icon+syntax in every detected IDE), `juv update` (self-update).

## For developers

```bash
cargo build --release          # produces target/release/juv.exe
juv run examples/calc.juv      # REPL calculator demo
juv test tests/golden          # 17 golden e2e suites
juv build windows              # self-extracting native .exe
juv build android              # signed .apk + .xapk (auto-installs SDK)
juv build linux                # real musl ELF x86_64 + aarch64
juv build ios                  # .ipa + signed-CI workflow
juv ide                        # installs .juv icon+syntax into your IDE
juv update                     # checks for a newer release (--apply installs it)
```

Juv looks familiar (Python-like syntax) but adds an implicit-return
model, destructuring `match`, and a parallel runtime — all with
**zero external dependencies** in the Rust workspace.

```juv
def calc(line):
    match line.split(" "):
        case [a, "+", b]: float(a) + float(b)
        case _: "usage : a op b"
```

## Everything included — honest self-containment audit

| Need | Status |
|---|---|
| Run `.juv` programs | `juv.exe` alone — nothing else to install |
| `build windows` | Self-extracting `.exe`, zero tooling |
| `build linux` | rustup musl targets auto-installed, no external toolchain |

Every push is validated by [`ci.yml`](.github/workflows/ci.yml) on
**windows-latest / ubuntu-latest / macos-latest** (+ windows-gnu):
`cargo test`, the 3 run engines, 17 golden e2e, `juv build` natif
and cross — see the badge above.
| `build android` | SDK + NDK **+ JDK (Temurin 21) + rust target** auto-installed into `~/.juvsdk` — nothing to install by hand |
| `build ios` | Unsigned `.ipa` locally; signed `.ipa` via generated GitHub `macos` workflow — no Mac needed |

No other downloads or manual steps: every tool the build pipeline
uses is either embedded, generated, or auto-installed.

## Project

- **~60 300 lines of Rust**, 7 crates — parser (`juv_syntax`),
  eval/VM (`juv_eval`), runtime builtins (`juv_rt`), GSP kernel
  (`juv_gsp`), codegen (`juv_cgen`), CLI (`juv_cli`), FFI bridge
  (`juv_ffi`). ~520 lines of `.juv` examples/tests.
- **Wiki (guide + troubleshooting): [WIKI.md](WIKI.md) ([FR](WIKI_FR.md))**
- Full documentation map: [docs/INDEX.md](docs/INDEX.md)
  ([FR](docs/INDEX_FR.md)) · API: [docs/api/builtins.md](docs/api/builtins.md)
- Editor support (icon, theme, syntax): [editors/README.md](editors/README.md)
- Changelog of work sessions: [JOURNAL.md](JOURNAL.md) · Roadmap:
  [TRACKING.md](TRACKING.md) · Governance: [GOVERNANCE.md](GOVERNANCE.md)

Repo rules: files ≤150 lines, zero external deps, French error
messages, commits as `fjjjuv`.
