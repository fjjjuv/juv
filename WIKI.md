<a id="top"></a>

# Juv Wiki — complete guide & troubleshooting

**English** · [Français](WIKI_FR.md) · [README](README.md) · [Docs index](docs/INDEX.md)

Everything needed to install, run, build apps, set up the editor,
switch languages and fix every known issue — nothing else to
download, no runtime to install.

> 🌐 **Official site: [juv.exiuslab.com](https://juv.exiuslab.com)** — [features](https://juv.exiuslab.com/fonctionnalites) · [examples](https://juv.exiuslab.com/exemples) · [guided install](https://juv.exiuslab.com/installer) · [interactive docs](https://juv.exiuslab.com/docs) — by [Exius](https://exiuslab.com)

<details>
<summary><b>📑 Contents</b> — click to expand</summary>

1. [Install & first run](#1-install--first-run)
2. [Everyday commands](#2-everyday-commands)
3. [Display language — `juv lang`](#3-display-language--juv-lang)
4. [Writing programs — cheat-sheet](#4-writing-programs--cheat-sheet)
5. [Examples & learning path](#5-examples--learning-path)
6. [Build apps — `juv build`](#6-build-apps--juv-build)
7. [Interop — ingest & foreign](#7-interop--ingest--foreign)
8. [Inspection & advanced commands](#8-inspection--advanced-commands)
9. [Environment variables & files](#9-environment-variables--files)
10. [Keeping Juv up to date](#10-keeping-juv-up-to-date)
11. [Editor setup — `juv ide`](#11-editor-setup--juv-ide)
12. [Troubleshooting](#12-troubleshooting)
13. [FAQ](#13-faq)
14. [Contributing & repo hygiene](#14-contributing--repo-hygiene)
</details>

## 1. Install & first run

### 1.1 Packages — one per OS on the [Releases page](https://github.com/fjjjuv/juv/releases) — or the [guided installer page](https://juv.exiuslab.com/installer) on the official site

| OS | Package (direct download) | How |
|---|---|---|
| Windows | [`Juv-Setup-0.2.4.exe`](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.2.4.exe) | GUI wizard — license → PATH → IDE setup, everything checked by default |
| Windows | [`juv.exe`](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | standalone binary, zero install — drop it anywhere and run it |
| Linux x86_64 | [`juv-0.2.4-linux-x86_64.run`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-x86_64.run) | `sh juv-*.run` → `~/.local/bin` + PATH |
| Linux ARM64 | [`juv-0.2.4-linux-aarch64.run`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-aarch64.run) | same — Raspberry Pi, ARM servers |
| Debian/Ubuntu x86_64 | [`juv_0.2.4_amd64.deb`](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.4_amd64.deb) | `sudo dpkg -i` → `juv` in `/usr/local/bin` |
| Debian/Ubuntu ARM64 | [`juv_0.2.4_arm64.deb`](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.4_arm64.deb) | same |
| Linux x86_64 (archive) | [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-x86_64.tar.gz) + [`install.sh`](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | `tar -xzf` then `sh install.sh` — rustup/deno style |
| Linux ARM64 (archive) | [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-linux-aarch64.tar.gz) + [`install.sh`](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | same |
| macOS Apple Silicon | [`.pkg`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-arm64.pkg) / [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-arm64.tar.gz) | unsigned — right-click → Open if Gatekeeper blocks |
| macOS Intel | [`.pkg`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-x86_64.pkg) / [`tar.gz`](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.4-macos-x86_64.tar.gz) | same — or build from source: `cargo build --release` |

`install.sh` extracts `juv` to `~/.local/bin` and writes PATH into
`.profile`/`.bashrc`/`.zshrc` — idempotent, re-runnable.
`.deb` is a real package (postinst symlinks `/usr/bin/juv`).
The Inno installer adds `juv` to the user PATH, broadcasts
`WM_SETTINGCHANGE`, runs `juv ide` and drops `examples\`.

**No runtime, no dependencies** are needed to run `.juv` programs —
the binary is fully self-contained.

### 1.2 Verify & first commands

```bash
juv --version
juv run hello.juv            # default VM engine
juv repl                     # interactive loop — try expressions live
juv test tests/golden        # 17 golden e2e suites (repo checkout)
juv update                   # check for a newer release
```

### 1.3 What Juv does on its own — zero manual steps

| Trigger | Juv handles automatically |
|---|---|
| Inno installer | user **PATH** + `WM_SETTINGCHANGE` broadcast, `juv ide`, `examples\` |
| `install.sh` | OS+arch detection → `~/.local/bin/juv` + PATH lines (idempotent) |
| `juv ide` | extension in **every detected IDE** — no global setting touched |
| `juv run` (≤1×/24 h) | silent version check → one line if newer; flag `~/.juv/update.flag` shared with the IDE |
| `juv build android` | cmdtools + platform + build-tools + NDK + JDK Temurin 21 → `~/.juvsdk`; `rustup target add aarch64-linux-android` |
| `juv build linux` | `rustup target add` musl x86_64 **+** aarch64 automatically |
| `juv test` / `juv run` | every run enriches `<f>.gspdb` — the crystal learns real signatures, next `run` compiles natively |

### 1.4 Uninstall

- **Windows**: *Settings → Apps* → Juv (the uninstaller also calls
  `juv ide --remove` to strip the IDE extension).
- **Linux `.run`/`tar.gz`**: delete `~/.local/bin/juv` and the PATH
  line added to your shell profile.
- **`.deb`**: `sudo dpkg -r juv`.
- Optional leftovers: `~/.juv/` (config + update flag) and
  `~/.juvsdk/` (Android/JDK toolchain).

## 2. Everyday commands

The five commands a user actually needs:

| Command | What it does |
|---|---|
| `juv run <file.juv>` | executes the program — bytecode VM by default |
| `juv repl` | interactive loop: type an expression, see the result |
| `juv test <dir>` | runs golden tests under a directory |
| `juv update [--apply]` | checks (+ downloads & swaps) the latest release |
| `juv ide` | installs syntax + icon in every detected IDE |

`juv run` flags:

| Flag | Effect |
|---|---|
| `--seq` | forces sequential evaluation (no parallelism) |
| `--par=N` | parallelism budget = N slots |
| `--no-vm` | tree-walking interpreter instead of the VM |
| `--opt` | runs the optimized graph |
| `--crystal` / `--no-crystal` | force/disable native recompilation of hot code |
| `--time` | prints execution time |

## 3. Display language — `juv lang`

All CLI messages and **runtime errors** are in **English by
default**; French is fully available.

| Way | Scope | Example |
|---|---|---|
| `juv lang fr` | persistent — writes `~/.juv/config` | every future command |
| `juv lang en` | persistent — switches back | — |
| `juv lang` | shows the current language + config path | `juv lang: en` |
| `JUV_LANG=fr` env var | one shell/process | `JUV_LANG=fr juv run x.juv` |
| `LANG`/`LC_*` | fallback detection | `fr_FR` locale → French |

Priority: **`JUV_LANG` > `~/.juv/config` (`lang`) > `LANG`/`LC_*`
> English**. The same setting covers runtime errors in `juv_rt`
and `juv_eval`:

```bash
$ juv run prog.juv
error: line 0: n_dot: different sizes

$ JUV_LANG=fr juv run prog.juv
erreur: ligne 0: n_dot : tailles différentes
```

The config file `~/.juv/config` is plain `key = "value"` lines and
survives upgrades; `juv lang` shows its path.

## 4. Writing programs — cheat-sheet

```juv
def fib(n):
    if n < 2: n
    else: fib(n-1) + fib(n-2)      # implicit return — no `return` needed

x = 10                           # one statement per line — no `;`
mut count = 0                    # `mut` = mutable variable
l = [1, 2, 3]
d = {"a" = 1}                    # list + dict (`=` inside dicts)
for k, v in d: print(k, v)
if "a" in d: print("found")
s = f"fib(10) = {fib(10)}"       # f-strings

class Point:
    def init(self, x, y):
        self.x = x
        self.y = y

match cmd:
    case ["add", a, b]: print(a + b)
    case _: print("?")

try: risky()
except e: print("caught", e)
finally: print("always")

seq [ slow(), print("after") ]   # seq = the ONLY ordering keyword
                                 # everything else may run parallel
```

Builtin groups (full reference: [docs/api/builtins.md](docs/api/builtins.md)):

| Group | Builtins |
|---|---|
| Core | `print input len range enumerate zip sorted str int float type list` |
| Lists/dicts | `push pop get del at has keys values items` |
| Strings | `upper lower split strip replace startswith endswith find count` |
| HOF | `map filter reduce any all sum min max abs reverse join` |
| Files | `read/write`, `basename dirname extname join_path mkdir rm cp mv ls is_dir csv_read csv_write` |
| System | `run_cmd sh date fmt_time read_stdin now clock sleep` |
| Network | `http_get http_post` → `{code, body}` |
| Robustness | `retry timeout memoize pmap pfilter` |
| Sets | `add discard union inter diff` |
| GPU/tensors | `n_*` family, `gpu_probe gpu_device` |
| Permissions | `has_permission ask_permission` + `wired_open/read/write/close` |
| Lifecycle hooks | `on_start on_pause on_resume on_usb` |

Coming from Python — notable differences:

- **One statement per line** — `;` is refused (`unexpected
  character ';'`); no walrus `:=`. Chained comparisons
  `1 < x < 10` work.
- **Closures**: rebind a captured variable only after
  `nonlocal n` (same keyword as Python).
- **Classes**: methods take `self` explicitly; `super()` and
  `@staticmethod` are supported. Protocol methods use bare names
  (no `__*__`): `init str len contains getitem setitem
  delitem iter next call neg abs bool int float enter exit`
  (`__repr__` → `str`), operator overloads `add sub mul div
  floordiv mod pow` (+`r*` reflected), comparisons
  `eq ne lt le gt ge`.
- **Literals**: `0xFF` `0b1010` `0o17` `1e3` `.5` `5.` all
  lex; `none/true/false` are lowercase; `\xNN` `\0` `\r` escapes
  work in strings.
- **Known limits**: `class D(B, C)` multiple inheritance is
  unsupported (clean parse error — compose instead); `try` has
  `except`/`finally` but no `else` clause; f-strings can't nest
  the same quote inside `{…}` (`f"{x {"y"}}"` refused — use the
  other quote or a temp variable); ints are `i64` — the literal
  `-9223372036854775808` overflows lexically, write
  `-9223372036854775807 - 1` or `big(...)` for exact bignum;
  `sleep` takes whole **seconds** (`sleep(0.01)` refused).

## 5. Examples & learning path

`juv run examples/<dir>/<file>.juv` — index + READMEs:
[examples/](examples/) — guided tour on the [official site](https://juv.exiuslab.com/exemples).

| Order | Project | Teaches |
|---|---|---|
| 1 | [`01-premiers-pas/`](examples/01-premiers-pas) | `hello`, `fib`, `calc` REPL, `features` tour |
| 2 | [`03-outil-cli/`](examples/03-outil-cli) | `wordcount` — a real CLI tool |
| 3 | [`04-api-client/`](examples/04-api-client) | `api_fetch` — HTTP + JSON + retry |
| 4 | [`06-data-pipeline/`](examples/06-data-pipeline) | CSV ETL — read/aggregate/report/write |
| 5 | [`05-sitegen/`](examples/05-sitegen) | static `.md` → `.html` site generator |
| 6 | [`02-parallele/`](examples/02-parallele) | `pmap`/`pfilter` — real parallel speedup |
| 7 | [`07-meta-langage/`](examples/07-meta-langage) | `mini_calc` — a mini-language in Juv |
| 8 | [`08-app-manifest/`](examples/08-app-manifest) | `app {}` → `juv build` packages |
| 9 | [`09-mediabox/`](examples/09-mediabox) | real Android app — PC-controlled WebView browser/media player |

Whole-language coverage: [`tests/golden/full.juv`](tests/golden/full.juv)
(runs identically on all 3 engines). Speed suite: [bench/](bench/).

## 6. Build apps — `juv build`

`juv build <target> [dir]` reads `dir/app.juv` — a literal `app {}`
block evaluated in a sandbox (no code executed):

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

| Command | Produces | Needs |
|---|---|---|
| `juv build windows` | self-extracting `.exe` | nothing |
| `juv build linux` | static musl ELF x86_64 **+** aarch64 | rustup musl targets (auto-added) |
| `juv build android` | **signed** `.apk` + `.xapk` | JDK + SDK/NDK + rust target — all auto → `~/.juvsdk` |
| `juv build ios` | unsigned `.ipa` + generated `juv-ios.yml` workflow | signed `.ipa` on a Mac or a `macos-*` runner |
| `juv build macos` | named abstention | run it on a Mac (Apple SDK) |

- **Permission names are API names** (fixed): `stockage`, `reseau`,
  `notifications`, `serial`, `usb`, `camera`, `micro`, `gps`,
  `gps_background`, `bluetooth`. Dict form `{"camera" = "message"}`
  sets the iOS/macOS usage text.
- **Android is zero-config** — `perms:`/`wired:` are optional: the
  build scans your sources (AST) and merges what the code actually
  calls (`ask_permission("camera")`, `wired_open(...)`) into the
  manifest. Dynamic `ask_permission(v)` args → build warning, declare
  them in `perms:` to be safe.
- At runtime, `ask_permission` pops the **real Android dialog**
  mid-app, `http_get`/`http_post` go through Java
  `HttpURLConnection` (platform HTTPS/certs), and `ui = "web"`
  shows a generated WebView — your bundled `index.html`, else an
  auto console where `print()` streams live.
- The app folder can live **anywhere** — the juv workspace is
  auto-detected when `juv` runs **from a repo checkout**; from
  the **installed** binary, set `JUV_WS=<juv source checkout>`
  (cross-targets `linux`/`android`/`ios` compile `libjuv` from
  it — `juv build windows` needs nothing).
- The generated `juv-ios.yml` runs `cargo build -p juv_ffi` —
  push it to a repo that **contains the juv workspace** (e.g. a
  fork of `fjjjuv/juv` with your app folder inside); otherwise
  vendor the crates.
- `juv dev` pushes + runs on a USB-plugged Android device (`adb`
  required) with logs filtered to the process.
- Incremental cache `.juvbuild/` — unchanged sources are never
  recompiled.

Deep spec: [docs/architecture/04-packaging-mobile-desktop.md](docs/architecture/04-packaging-mobile-desktop.md).

## 7. Interop — ingest & foreign

Two doors into other languages — details in
[docs/architecture/03-interop.md](docs/architecture/03-interop.md):

**`foreign`** calls foreign code *from* Juv:

```juv
foreign "python:math": sqrt(x) -> float
foreign "kernel32.dll": GetTickCount() -> int
foreign "file.wasm": f(a) -> int
```

Prefixes: C-ABI libs (`.dll`/`.so`), `python:`, `node:` (living
worker processes), `wasm:` (built-in host), `java:`, `dotnet:`,
`ruby:`, `php:`… Marshalling: int/bool/float/str/list/struct-ptr.
Functions only — a foreign *variable* (`pi -> float`) is refused.

**`juv ingest`** lowers foreign *source* into Juv (X1):

```bash
juv ingest script.py        # writes script.juv
juv ingest --run script.py  # lower + run in one step
```

Supported front-ends: Python, JavaScript
(`.js/.ts/.tsx/.mjs/.cjs`), Lua, C, Rust, Julia, R, Elixir.
Coverage is deliberately honest — unmapped module calls, Python
`with` outside `open(...)`, JS `Promise`/timers/`require(npm)`
and `.json()` responses, Lua metatables/`self` in functions,
Julia `factorial`/macros, Rust `{:?}` debug formatting, Rust
enum-variant patterns (`Ok(n) =>`), unknown file extensions
and TypeScript type annotations are *refused with a located
error* rather than emitting broken juv. `from X import Y`
binds known names (`math.sqrt`→`sqrt`; a sibling `x.py`→`x.y`
once ingested too — warned otherwise); `s.join(list)` /
`s.format(...)` map to `join(list, s)` / `rformat`; `fn.__name__`
isn't refused at ingest — it fails cleanly at run time;
`juv ingest --strict` turns local-import warnings into errors.

## 8. Inspection & advanced commands

For contributors and the curious — each shows one internal stage:

| Command | Shows |
|---|---|
| `juv lex <file>` | the token stream (lexer output) |
| `juv graph <file>` | the deduplicated semantic graph (GSP) |
| `juv opt <file>` | the graph after optimization passes |
| `juv poly <file>` | polyhedral IR: loop nests + dependencies |
| `juv bytecode <file>` | the VM opcode listing |
| `juv trace <file>` | run + execution traces → `.gspdb` (binary JUVG2) |
| `juv trace --text <file>` | same, human-readable JUVG1 format |
| `juv trace --vm <file>` | VM-level trace |
| `juv germe <file>` | writes `<file>.juvgerm` — portable seed (I-7) |
| `juv eclore <file.juvgerm>` | hatches the seed → per-CPU crystal |
| `juv metrics <file>` | run + peak RSS/CPU report |

## 9. Environment variables & files

| Variable / path | Effect |
|---|---|
| `JUV_LANG` | display language `en`/`fr` (overrides config) |
| `JUV_WS` | workspace root override (build/ingest internals) |
| `JUV_GPU` | `off`, or whitelist `vulkan`,`cuda`,`metal`,`opencl` (comma list) |
| `JUV_GPUDEBUG=1` | prints the GPU backend probe |
| `JUV_AST` / `JUV_VMDUMP` / `JUV_CG_DEBUG` | debug dumps (dev) |
| `JUV_INGEST_PY` | Python interpreter override for ingest tests |
| `JUV_JAVA_CP` | extra classpath for `java:` foreign calls |
| `~/.juv/config` | persistent settings (`lang = "fr"`…) — survives upgrades |
| `~/.juv/update.flag` | shared once-a-day update-check flag (CLI + IDE) |
| `~/.juvsdk/` | auto-installed Android SDK/NDK/JDK + musl compat stubs |
| `<file>.gspdb` | persisted graph + learned traces (crystal) — safe to delete |

## 10. Keeping Juv up to date

`juv update` reads `latest.json` from a **public gist**
([live version](https://gist.github.com/fjjjuv/c4f857b160531867ff54364cb45ce685#file-latest-json)).
Once every 24 h, `juv run` also checks silently — one discreet
line if newer, never blocking (cache: `~/.juv/update.flag`,
shared with the IDE extension).

- `juv update --apply` / `juv upgrade`: downloads `juv.exe` and
  swaps it atomically — the old binary is kept as `juv.old.exe`
  (rollback on failure). On a private repo the download falls back
  to your `git` credential-manager token; on a public repo it's
  anonymous.
- Clean reinstall alternative: run the new Inno Setup installer —
  it upgrades in place (same AppId).
- Release checklist (maintainer): bump [Cargo.toml](Cargo.toml) →
  run [installer/release.sh](installer/release.sh) — builds → tag →
  release → assets → gist → reinstall, all automated.

## 11. Editor setup — `juv ide`

```bash
juv ide            # installs icon+syntax into every detected IDE
juv ide --remove   # uninstalls everywhere + strips legacy iconTheme
```

Detects `.vscode`, `.windsurf`, `.devin`, `.cursor`, `.vscodium`,
`.vscode-oss`, `.windsurf-next`. Extension files are embedded in
the binary — zero download. `juv ide` **never writes
`settings.json`**: the `.juv` icon comes from `languages[].icon`
and works with any icon theme. For a dedicated *explorer* icon,
associate `*.juv` in a full icon theme (e.g. Material Icon Theme).

Last step: `Ctrl+Shift+P` → `Developer: Reload Window`.

A **▶ Run button** appears in the editor title bar on `.juv` files
(and in the explorer right-click): saves + runs `juv run <file>`
in an integrated terminal. Command id: `juv.run`. The extension
also checks for Juv updates once a day via the shared flag and can
run `juv update --apply` itself.

## 12. Troubleshooting

Interactive version with search: [juv.exiuslab.com/docs](https://juv.exiuslab.com/docs).

| Symptom | Cause | Fix |
|---|---|---|
| `unreadable — app.juv requis` | not in an app dir | `cd` into the folder containing `app.juv` |
| `manifeste: '=' attendu` | manifest syntax | `name = "x"` (with `=`), not `name "x"` |
| `unexpected character ';'` | `;` is not a separator | one statement per line (Python-style) |
| `cargo could not find Cargo.toml` | build from an app dir | workspace auto-detected now — else set `JUV_WS` |
| errors in English, want French | default language | `juv lang fr` or `JUV_LANG=fr` |
| `unknown permission 'x'` | typo in `perms`/`wired` | valid names: `stockage reseau notifications serial usb camera micro gps gps_background bluetooth` |
| `adb` not found (`juv dev`) | platform-tools missing | `~/.juvsdk` installs them via sdkmanager |
| `libcurl`/`wininet` error on `http_*` | HTTP backend missing | Linux: install libcurl; Windows: built-in |
| GPU ignored / wrong backend | env selection | `JUV_GPU=vulkan` (or `off`); `JUV_GPUDEBUG=1` shows the probe |
| `Accès refusé` on rebuild | old `juv.exe` still running | `taskkill //PID <pid> //F` (Windows) |
| no `.juv` icon in IDE | extension not installed | `juv ide` + Reload Window; explorer icon → `*.juv` association in an icon theme |
| `juv update` can't download | private repo, no token | public repo → anonymous works; else `git credential` token needed |
| `.ipa` unsigned | `codesign`/Xcode absent | expected — run generated `juv-ios.yml` on a `macos-*` runner |
| stale `update.flag` → no check | 24 h throttle | delete `~/.juv/update.flag` |
| NDK `.cmd` linker fails | spaces in project path | fixed — `clang.exe` + `--target=` used directly |
| javac `cannot find symbol Manifest` | permission import | fixed — fully-qualified `android.Manifest.permission.*` |
| d8 `class file version 65` | JDK21 emits v65 | fixed — javac runs `--release 11` |
| `.ipa` unreadable | bad ZIP central header | fixed in `zipw` |
| musl link: `lld`/`-ldl` missing | self-contained gaps | fixed — rustup `rust-lld` + stub archives in `~/.juvsdk/compat` |
| stack overflow on deep recursion | native limit | Juv's depth guard fires first — increase `--par` seq or restructure; report if it crashes instead of a clean error |
| `invalid integer` on `-9223372036854775808` | `9223372036854775808` overflows `i64` lexically | write `-9223372036854775807 - 1`, or `big(...)` for exact bignum |
| `/tmp/…` resolves to `C:\tmp` | POSIX absolute path on Windows = **drive root**, not MSYS `/tmp` | use `join_path`, relative paths, or `env_var("TEMP")` |
| wasm rejected: `Tag section must appear before Global` | exception-section ordering stricter than the spec | reorder sections or drop `try_table` — full support tracked |
| `try`/`except`/`else:` refused | `try..else` is not in juv | keep `try`/`except`/`finally`; put the success path inside `try` or behind a flag |
| `class A(B, C)` refused | single inheritance only | pick one base or compose |
| `sleep attend int` on `sleep(0.01)` | `sleep(n)` takes whole **seconds** | no sub-second sleep builtin (v0) — restructure or busy-check in a loop |
| `retry` does nothing expected | signature is `retry(f, n[, delay_ms])` — fn first, delay in **ms** | `retry(f, 3, 500)` |
| `build android`/`linux` abstains | cross-builds need the juv **workspace**, not just the binary | `JUV_WS=<path to juv repo>` or run inside a clone |
| `juv-ios.yml` fails on the runner | the generated workflow assumes the juv workspace on `macos-*` | check out the juv repo there or set `JUV_WS` |
| dict keys come out sorted, not in write order | juv dicts iterate in **sorted-key order** (BTreeMap), unlike Python insertion order | write order-independent code, or keep a `[(k, v)]` list to preserve insertion |

## 13. FAQ

**Is the repo public?** Releases + the `latest.json` gist are
public-facing; the updater needs no account on a public repo.

**Where does Juv put files?** `~/.juv/` (config + update flag),
`~/.juvsdk/` (toolchains), `<file>.gspdb` next to sources,
`.juvbuild/` inside app folders. Nothing else is written.

**Is it really zero-dependency?** Yes — one static binary; the
Rust workspace has no external crates; system tools (adb, javac)
are only invoked when you build for their OS.

**Why do my dicts use `=` and not `:`?** Juv chose `{"a" = 1}` —
documented syntax, see [tests/golden/full.juv](tests/golden/full.juv).

**macOS binary?** Build from source — Apple SDK is required for
linking; no cross-build exists.

**Parallelism — do I control it?** Everything independent runs in
parallel within `PAR_BUDGET` (2×cores); `seq` is the only ordering
keyword; `--seq` disables it entirely.

**Different results interpreter vs VM?** That's a bug — golden
tests assert identical output on all engines; please report.

## 14. Contributing & repo hygiene

- Files ≤150 lines · zero external deps · commits as `fjjjuv` only.
- Every feature: unit + golden + stress test —
  `cargo test --workspace` + `juv test` [tests/golden](tests/golden) (17/17).
- Workflow: [GOVERNANCE.md](GOVERNANCE.md) ·
  [CONTRIBUTING.md](CONTRIBUTING.md) · issues/PRs welcome;
  PRs are checked by the [Danger workflow](.github/workflows/danger.yml)
  (file size, tests, `_FR` doc mirrors).
- Docs: canonical English, `*_FR.md` mirrors —
  [docs/INDEX.md](docs/INDEX.md).

<p align="right"><a href="#top">⌃ back to top</a></p>
