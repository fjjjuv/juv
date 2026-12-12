<a id="top"></a>

# Juv

**English** · [Français](README_FR.md)

> **Python-simple to write, C-native to run** — and it imports your
> existing Python, JavaScript, C or Rust code instead of replacing it.
> `juv build` turns one folder into real installable apps for Windows,
> Linux, Android, iOS and macOS. Learn it in an afternoon; grow into
> causal graphs, tensors, GPU and native compilation.

![ci](https://github.com/fjjjuv/juv/actions/workflows/ci.yml/badge.svg)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![core](https://img.shields.io/badge/core-Rust-orange)
![deps](https://img.shields.io/badge/deps-0-brightgreen)

<details>
<summary><b>📑 Contents</b> — click to expand · new here → <b>For everyone</b> · developer → <b>For developers</b></summary>

**Part 1 — For everyone**

- [What is Juv, in plain words?](#what-is-juv-in-plain-words)
- [Install](#install)
- [Your first program](#your-first-program)
- [Examples to explore](#examples-to-explore)

**Part 2 — For developers**

- [Why Juv](#why-juv)
- [Batteries included](#batteries-included)
- [Ship real apps — `juv build`](#ship-real-apps--juv-build)
- [Under the hood](#under-the-hood)
- [Develop](#develop)
- [Documentation](#documentation)
- [Community](#community)
- [Project](#project)
</details>

## For everyone

*No programming experience needed — this part explains everything
in plain words.*

### What is Juv, in plain words?

Juv is a **tool for writing programs**. A program is just a recipe:
a list of instructions the computer follows exactly. You write that
recipe in a text file (one instruction per line, in a language that
looks like Python — one of the easiest to read), then you run it
with a single command: `juv run`.

Three things make Juv different:

1. **It's fast.** Simple languages are usually slow. Juv can turn
   your recipe into the same kind of code fast languages like C
   produce — measured ≈×150 faster on a number-crunching test.
2. **It understands other languages.** Already have Python,
   JavaScript, C or Rust code? Juv can use it directly instead of
   making you rewrite everything.
3. **It ships real apps.** One command — `juv build` — turns a
   folder into an installable app for Windows, Linux, Android,
   iOS or macOS. Nothing else to install.

You don't need to be a developer to start: the `examples/` folder
begins with `01-premiers-pas/` ("first steps") — short files you
can read, run and tweak within minutes.

### Install

**[📦 Releases](https://github.com/fjjjuv/juv/releases)** — one
package per OS, click to download:

| OS | Package | Install |
|---|---|---|
| Windows | [Juv-Setup-0.1.5.exe](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.1.5.exe) | GUI wizard: license → PATH → IDE |
| Windows | [juv.exe](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | standalone — runs `.juv` with nothing else |
| Linux x86_64 | [juv-0.1.5-linux-x86_64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.5-linux-x86_64.run) | `sh juv-*.run` → `~/.local/bin` + PATH |
| Linux ARM64 | [juv-0.1.5-linux-aarch64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.5-linux-aarch64.run) | same — Raspberry Pi, ARM servers |
| Debian/Ubuntu | [amd64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.1.5_amd64.deb) / [arm64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.1.5_arm64.deb) | double-click → Software, or `sudo dpkg -i` |
| macOS | [Juv-0.1.5.pkg](https://github.com/fjjjuv/juv/releases/latest/download/Juv-0.1.5.pkg) / [juv-0.1.5-macos-universal.tar.gz](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.5-macos-universal.tar.gz) | built by the release CI (`macos-14`) — universal arm64+x86_64 .pkg GUI installer |
| Linux (archives) | [.tar.gz x86_64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.5-linux-x86_64.tar.gz) / [.tar.gz ARM64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.1.5-linux-aarch64.tar.gz) / [install.sh](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | rustup/deno style |

On Windows, the setup wizard does everything for you (it adds
`juv` to your PATH and configures your editor). On Linux/macOS,
one terminal command is enough. Then check it works:

```bash
juv --version
```

### Your first program

Create a file named `hello.juv` containing this single line:

```juv
print("hello, juv")
```

Then, in a terminal in that folder:

```bash
juv run hello.juv
```

It prints `hello, juv`. `print` is the simplest builtin command —
it tells the computer to display text on screen. That's the whole
loop: **write a file → `juv run` → see the result**.

A few more commands you'll use:

```bash
juv test tests/golden  # runs the built-in test suites
juv build windows      # packages an app folder → real .exe
juv ide                # adds Juv syntax highlighting to your editor
juv update             # checks for a newer version (--apply installs it)
juv lang fr            # switches error messages to French
```

### Examples to explore

Eight documented mini-projects — `juv run examples/<dir>/<file>.juv`
(index + per-project READMEs: [examples/](examples/)):

| Project | What it does |
|---|---|
| `01-premiers-pas/` | first steps — `hello`, `fib`, `calc` REPL, `features` tour |
| `02-parallele/` | `pmap`/`pfilter` — real parallel speedup |
| `03-outil-cli/` | `wordcount` — a real command-line tool |
| `04-api-client/` | `api_fetch` — fetch data from a web API |
| `05-sitegen/` | turns `.md` notes into a static `.html` site |
| `06-data-pipeline/` | CSV processing — read/aggregate/report/write |
| `07-meta-langage/` | `mini_calc` — a mini-language written in Juv |
| `08-app-manifest/` | `app {}` → `juv build` native packages |

<p align="right"><a href="#top">⌃ back to top</a></p>

## For developers

*This part assumes familiarity with programming concepts.*

### Why Juv

Juv is a programming language **and** a toolchain. The idea:
whatever is long, complex or repetitive in other languages becomes
a single call — while the engine underneath stays radically simple.

- **Syntax you already know** — Python-like `def`/`class`/`match`,
  implicit return, f-strings, destructuring. No `if __name__`,
  no boilerplate, no plugin, no config file.
- **Parallel by default** — the causal runtime executes independent
  work on its own; `seq` is the *only* explicit ordering keyword.
- **One binary does everything** — run scripts, run tests, package
  apps for 5 OSes, self-update, configure your IDE.
- **Zero external dependencies** — the whole workspace is ~62k
  lines of Rust across 521 files, Apache-2.0, error messages in
  English by default (French via `juv lang fr` or `JUV_LANG=fr`).
- **Polyglot by construction** — `juv ingest` lowers Python (full
  stdlib parity), JS, Lua, C, Rust, Julia, R, Elixir into the same
  causal graph; `foreign` calls C directly. No walled garden, no
  package-manager lock-in.
- **Two audiences, one language** — `examples/01-premiers-pas/` gets
  a beginner running in minutes; the same runtime exposes causal
  graphs, n-dim tensors, GPU auto-dispatch and `.gspdb` native
  recompilation to power users.

### Batteries included

The boring 90% of real programs is one call away:

| Domain | Builtins |
|---|---|
| Files & paths | read/write, `basename`/`dirname`/`join_path`/`mkdir`/`rm`/`cp`/`mv`/`ls` (glob), `is_dir`, `csv_read`/`csv_write` |
| Network | `http_get`/`http_post` → `{code, body}` via the OS TLS stack |
| Robustness | `retry`, `timeout`, `memoize`, `pmap`/`pfilter` (ordered, thread pool) |
| Time & system | `now`/`date`/`fmt_time`, `sleep`, `run_cmd`/`sh` → `{out, err, code}` |
| Strings & data | `split`/`strip`/`replace`, `map`/`filter`/`reduce`, sets, dicts |
| Compute | n-dim tensors (`n_*`), **GPU auto** (Vulkan→CUDA→Metal→OpenCL, CPU fallback), bignum exact, shared memory `shm_*` zero-copy |
| Interop | `foreign` C + callbacks, Python/Node bridges, own wasm host + Component Model |

### Ship real apps — `juv build`

An `app {}` manifest plus your `.juv` files becomes an installable
artifact — no toolchain to install by hand:

| Target | Output |
|---|---|
| Windows | self-extracting `.exe` (GUI installer available) |
| Linux x86_64 / ARM64 | static musl ELF binaries |
| Android | **signed** `.apk` + `.xapk` — javac→d8→aapt→zipalign→apksigner; SDK/NDK/JDK auto-installed in `~/.juvsdk` |
| iOS | `.ipa` — unsigned locally, signed via the generated GitHub `macos` workflow (or any Mac) |
| macOS | universal `.pkg` + `tar.gz` — built by the release CI |

Every tool the pipeline needs is embedded, generated or
auto-installed: rustup musl targets for Linux, `~/.juvsdk` for
Android. Nothing to download, nothing to configure.

### Under the hood

```
file.juv → juv_syntax → AST → juv_gsp → GSP → juv_eval → output
                                     ▲
                               juv_rt (builtins, RtValue)
```

The **GSP is hash-consed**: each unique sub-expression exists once —
the foundation for incremental compilation. Three execution engines:
bytecode **VM** (default for compilable functions), tree-walking
interpreter, and **C codegen** (`juv build`/`--opt`, ≈×150 measured
on fib(25)). A "crystal" path (`refondre`, `.gspdb` traces) learns
real signatures and recompiles hot code natively.

| Crate | Role |
|---|---|
| `juv_syntax` | lexer + parser → AST |
| `juv_gsp` | AST → deduplicated causal graph |
| `juv_rt` | `RtValue` + all builtins |
| `juv_eval` | causal/parallel evaluation |
| `juv_cgen` | native C codegen |
| `juv_ffi` | C ABI / JNI bridge (`libjuv`) |
| `juv_cli` | `juv` command-line |

Front-ends too: `juv ingest` lowers foreign code (Python with full
stdlib parity, JS v1→v18, Lua, C, Rust, Julia, R, Elixir…) into the
same GSP — interoperability by construction, not by binding.

### Develop

```bash
cargo build --release     # target/release/juv(.exe)
cargo test --workspace    # all tests
juv run examples/01-premiers-pas/calc.juv # try it
juv test tests/golden     # golden e2e
```

House rules: files ≤150 lines, zero external dependencies,
error messages in English by default (`juv lang fr` for French),
every feature ships with unit + golden + stress tests. See
[GOVERNANCE.md](GOVERNANCE.md) for the workflow.

### Documentation

- **[WIKI.md](WIKI.md)** / [WIKI_FR.md](WIKI_FR.md) — full guide + troubleshooting
- **[docs/INDEX.md](docs/INDEX.md)** — complete documentation map
- [docs/api/builtins.md](docs/api/builtins.md) — builtin reference
- [docs/architecture/](docs/architecture/) — vision, GSP, causal model, interop, packaging
- [docs/tmad/SPEC.md](docs/tmad/SPEC.md) — language spec
- [editors/README.md](editors/README.md) — IDE setup (`juv ide`)
- [TRACKING.md](TRACKING.md) — roadmap · [JOURNAL.md](JOURNAL.md) — session log

### Community

- [Code of conduct](CODE_OF_CONDUCT.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)
- [GOVERNANCE.md](GOVERNANCE.md) — vision + decision rules

### Project

- **~62 000 lines of Rust** in 521 files, 7 crates — parser,
  evaluator/VM, runtime builtins, GSP kernel, C codegen, CLI,
  FFI bridge — plus ~2 900 lines of `.juv` examples and tests.
- Every push is validated by CI on windows/ubuntu/macos
  (+ windows-gnu): `cargo test`, 3 run engines, 17 golden e2e,
  native and cross `juv build`.
- Repo rules: files ≤150 lines, zero external deps, commits as
  `fjjjuv`. License: [Apache-2.0](LICENSE).

<p align="right"><a href="#top">⌃ back to top</a></p>
