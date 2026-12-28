<a id="top"></a>

# Juv

**English** · [Français](README_FR.md)

> **Python-simple to write, C-native to run** — and it imports your
> existing Python, JavaScript, C or Rust code instead of replacing it.
> `juv build` turns one folder into real installable apps for Windows,
> Linux, Android, iOS and macOS. Learn it in an afternoon; grow into
> causal graphs, tensors, GPU and native compilation.

[![ci](https://github.com/fjjjuv/juv/actions/workflows/ci.yml/badge.svg)](https://github.com/fjjjuv/juv/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![core](https://img.shields.io/badge/core-Rust-orange)
![deps](https://img.shields.io/badge/deps-0-brightgreen)

> 🌐 **Official website: [juv.exiuslab.com](https://juv.exiuslab.com)** — interactive docs with search, guided examples and downloads · a project by [Exius](https://exiuslab.com)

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

Juv is a **programming language** — a text notation for telling the
computer what to do — plus the tool that runs it. You write a small
text file, one instruction per line, in a syntax close to Python
(the most widely-used readable notation), and run it with a single
command: `juv run`.

Three things set it apart:

1. **It's fast.** Beginner-friendly languages are usually slow.
   Juv can compile the same file into native code — measured
   ≈×150 faster than its interpreter on a compute test.
2. **It works with what you already have.** Existing Python,
   JavaScript, C or Rust code can be used directly instead of
   being rewritten.
3. **It produces real applications.** One command — `juv build` —
   turns a project folder into an installable app for Windows,
   Linux, Android, iOS or macOS, with no additional setup.

No programming background is required to try it: the `examples/`
folder starts with `01-premiers-pas/` ("first steps"), short files
meant to be read, run and modified in minutes.

### Install

📥 Prefer a guided install? Everything is on the **[official site](https://juv.exiuslab.com/installer)** — one page per OS.

**[📦 Releases](https://github.com/fjjjuv/juv/releases)** — one
package per OS, click to download:

| OS | Package | Install |
|---|---|---|
| Windows | [Juv-Setup-0.2.3.exe](https://github.com/fjjjuv/juv/releases/latest/download/Juv-Setup-0.2.3.exe) | GUI wizard: license → PATH → IDE |
| Windows | [juv.exe](https://github.com/fjjjuv/juv/releases/latest/download/juv.exe) | standalone — runs `.juv` with nothing else |
| Linux x86_64 | [juv-0.2.3-linux-x86_64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-x86_64.run) | `sh juv-*.run` → `~/.local/bin` + PATH |
| Linux ARM64 | [juv-0.2.3-linux-aarch64.run](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-aarch64.run) | same — Raspberry Pi, ARM servers |
| Debian/Ubuntu | [amd64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.3_amd64.deb) / [arm64.deb](https://github.com/fjjjuv/juv/releases/latest/download/juv_0.2.3_arm64.deb) | double-click → Software, or `sudo dpkg -i` |
| macOS Apple Silicon | [.pkg](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-arm64.pkg) | double-click → installs to `/usr/local/bin` (unsigned — right-click → Open if Gatekeeper blocks; [tar.gz](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-arm64.tar.gz) also available) |
| macOS Intel | [.pkg](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-x86_64.pkg) | same — or build from source: `cargo build --release` ([tar.gz](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-macos-x86_64.tar.gz)) |
| Linux (archives) | [.tar.gz x86_64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-x86_64.tar.gz) / [.tar.gz ARM64](https://github.com/fjjjuv/juv/releases/latest/download/juv-0.2.3-linux-aarch64.tar.gz) / [install.sh](https://github.com/fjjjuv/juv/releases/latest/download/install.sh) | rustup/deno style |
| Homebrew (macOS/Linux) | `brew tap fjjjuv/juv && brew install juv` | [fjjjuv/homebrew-juv](https://github.com/fjjjuv/homebrew-juv) — installs to the brew prefix, `brew upgrade` for updates |

> 🔧 Maintainers: cutting a release? See [RELEASING.md](RELEASING.md) — site, README links, `juv update` and Homebrew all auto-update from the release assets.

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

It prints `hello, juv`. `print` displays text on screen — that is
the complete workflow: **write a file → `juv run` → see the result**.

A few more commands you'll use:

```bash
juv test tests/golden  # runs the built-in test suites
juv build windows      # packages an app folder → real .exe
juv ide                # adds Juv syntax highlighting to your editor
juv update             # checks for a newer version (--apply installs it)
juv lang fr            # switches error messages to French
```

### Examples to explore

Nine documented mini-projects — `juv run examples/<dir>/<file>.juv`
(index + per-project READMEs: [examples/](examples/) — guided tour: [juv.exiuslab.com/exemples](https://juv.exiuslab.com/exemples)):

| Project | What it does |
|---|---|
| [`01-premiers-pas/`](examples/01-premiers-pas/) | first steps — `hello`, `fib`, `calc` REPL, `features` tour |
| [`02-parallele/`](examples/02-parallele/) | `pmap`/`pfilter` — real parallel speedup |
| [`03-outil-cli/`](examples/03-outil-cli/) | `wordcount` — a real command-line tool |
| [`04-api-client/`](examples/04-api-client/) | `api_fetch` — fetch data from a web API |
| [`05-sitegen/`](examples/05-sitegen/) | turns `.md` notes into a static `.html` site |
| [`06-data-pipeline/`](examples/06-data-pipeline/) | CSV processing — read/aggregate/report/write |
| [`07-meta-langage/`](examples/07-meta-langage/) | `mini_calc` — a mini-language written in Juv |
| [`08-app-manifest/`](examples/08-app-manifest/) | `app {}` → `juv build` native packages |
| [`09-mediabox/`](examples/09-mediabox/) | real Android app — PC-controlled WebView browser/media player |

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
- **Zero external dependencies** — the whole workspace is ~67k
  lines of Rust across 637 files, Apache-2.0, error messages in
  English by default (French via `juv lang fr` or `JUV_LANG=fr`).
- **Polyglot by construction** — `juv ingest` lowers Python, JS,
  Lua, C, Rust, Julia, R and Elixir into the same causal graph;
  `foreign` calls C directly. No walled garden, no package-manager
  lock-in.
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
| Compute | n-dim tensors (`n_*`), **GPU auto** (Vulkan→CUDA→Metal→OpenCL, CPU fallback), bignum exact (`big(n)` then `big_add`/`big_sub`/`big_mul`/`big_div`/`big_rem`/`big_cmp`; floats: `bigf_*`), shared memory `shm_*` zero-copy |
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
| macOS | `.app` + `tar.gz` — run `juv build` on a Mac (Apple SDK) |

Every tool the pipeline needs is embedded, generated or
auto-installed: rustup musl targets for Linux, `~/.juvsdk` for
Android. Nothing to download, nothing to configure — except the
cross-targets (`linux`, `android`, `ios`) which compile `libjuv`
from a juv workspace: auto-detected when `juv` runs from a repo
checkout, **set `JUV_WS=<juv source checkout>` from the
installed binary**. `juv build windows` needs nothing.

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
| `juv_setup` | Windows GUI installer (embeds `juv.exe`) |

Front-ends too: `juv ingest` lowers foreign code (Python, JS,
Lua, C, Rust, Julia, R, Elixir…) into the same GSP —
interoperability by construction, not by binding.

Ingest coverage is deliberately honest: mapped stdlib calls are
translated (`os`/`math`/`json`/`sys`, Node `fs`/`path`, Lua
`string`/`math`/`table`, R vectorisation…), common idioms are
supported (async→sync warnings, `require`, arrow functions,
anonymous functions, named tuples), and anything else fails with
a *located* error (`file: line` + source excerpt) rather than
emitting broken juv. npm packages and unmapped module calls are
refused; `juv ingest --strict` turns local-import warnings into
errors too.

| Front-end | Translated | Refused with a located error |
|---|---|---|
| Python | `os/math/json/sys` common calls, `except E as e`, `with open(f)` (read mode), list/dict/set comprehensions + genexp args, `__*__` dunders → Juv protocol names (`init`, `str`, `len`, `add`, `eq`…), `super()`, `@staticmethod`, sci/hex/bin/oct literals, `None/True/False`, walrus `:=`, Python list methods (`append`, `pop(i)`, `count`…) | `with` on non-`open` managers, `open` write modes, unmapped module attrs/calls (unmapped `__*__` names stay verbatim → clean error at run) |
| JS + TS | functions, classes (+`static` → `@staticmethod`), arrow fns, `for-of`, spread, template literals, `require`, `Math`/`console`, `fetch(url)`; accepts `.js .ts .tsx .mjs .cjs` | `Promise`, timers, `.then/.catch/.finally`, `fetch` + options, npm packages, TS type annotations |
| Rust | `r*` shim incl. `rformat` (`{:.N}` = Rust decimals) | enum-variant patterns (`Ok(n) =>`), `{:?}` |
| C, Lua, Julia, R, Elixir | mapped stdlib calls + common idioms | unmapped calls → located error |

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

- **[🌐 juv.exiuslab.com](https://juv.exiuslab.com)** — official site: [features](https://juv.exiuslab.com/fonctionnalites) · [examples](https://juv.exiuslab.com/exemples) · [install](https://juv.exiuslab.com/installer) · [docs](https://juv.exiuslab.com/docs) — interactive, search, FR/EN
- **[WIKI.md](WIKI.md)** / [WIKI_FR.md](WIKI_FR.md) — full guide + troubleshooting
- **[docs/INDEX.md](docs/INDEX.md)** — complete documentation map
- [docs/api/builtins.md](docs/api/builtins.md) — builtin reference
- [docs/architecture/](docs/architecture/) — vision, GSP, causal model, interop, packaging
- [docs/tmad/SPEC.md](docs/tmad/SPEC.md) — language spec
- [editors/README.md](editors/README.md) — IDE setup (`juv ide`)
- [TRACKING.md](TRACKING.md) — roadmap & milestone notes

### Community

**Contributions welcome — every bit helps, even the small stuff**
(a typo, a translated doc, a new example). Come say hi in
[issues](https://github.com/fjjjuv/juv/issues) or open a PR —
see [CONTRIBUTING.md](CONTRIBUTING.md) for the house rules.

- [Code of conduct](CODE_OF_CONDUCT.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)
- [GOVERNANCE.md](GOVERNANCE.md) — vision + decision rules

### Project

- **~67 000 lines of Rust** in 637 files, 8 crates — parser,
  evaluator/VM, runtime builtins, GSP kernel, C codegen, CLI,
  FFI bridge — plus ~1 000 lines of `.juv` examples and tests.
- Every push is validated by CI on windows/ubuntu/macos
  (+ windows-gnu): `cargo test`, 3 run engines, 17 golden e2e,
  native and cross `juv build`.
- Repo rules: files ≤150 lines, zero external deps, commits as
  `fjjjuv`. License: [Apache-2.0](LICENSE).

<p align="right"><a href="#top">⌃ back to top</a></p>
