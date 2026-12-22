# Contributing to Juv

[Français](CONTRIBUTING_FR.md) · **English**

Thanks for your interest — **every contribution counts**, even a
typo fix, a doc tweak or a translated example. Juv is a young
solo project, and we're genuinely happy to welcome new hands.
The house rules below exist to keep it clean; they're easy to
follow, and if you're unsure whether your change fits, just open
an issue and we'll talk it through.

## Before anything

- Read [GOVERNANCE.md](GOVERNANCE.md) (vision + decision rules) and
  [TRACKING.md](TRACKING.md) (what's open — `[ ]` items are the
  real backlog).
- Search existing issues/PRs before opening a new one.
- Cutting a release? Read [RELEASING.md](RELEASING.md) first —
  asset names are a contract (site, README and `juv update`
  depend on them).

## Setup

```bash
git clone https://github.com/fjjjuv/juv.git && cd juv
cargo build            # debug
cargo test --workspace # every test must stay green
./target/debug/juv.exe run examples/01-premiers-pas/fib.juv
```

Rust **stable**, `windows-gnu` is the reference toolchain (MSVC CI
job too). No `cargo add` — **zero external dependency is a hard
rule**; std only. Exceptions are possible in theory, but they'd
need a discussion first — please open an issue rather than
bundling one into a PR.

## The house rules

Small fixes (typos, docs, examples) don't need to tick every
box — just mention what you touched in the PR.

- **≤ ~150 lines per source file** — split into a submodule
  instead of growing one.
- **Error messages in English** by default, code comments in
  English where they explain *why*.
- New feature = **unit test + golden e2e** (`juv test tests/golden`)
  + a line in `TRACKING.md` (detail in local `JOURNAL.md`, not versioned).
- Docs: English file is canonical + `_FR` mirror kept in sync
  (cross-link headers at the top of both).
- Keep `cargo build` + `cargo test` green on your change.

## Translations welcome

Juv speaks English first, French on demand — help is very welcome
to widen that:

- **CLI**: `JUV_LANG=fr` or `juv lang fr` switches banners/status
  messages (persisted in `~/.juv/config`). The machinery is
  `crates/juv_cli/src/lang.rs` (`t("fr", "en")`) — covering more
  commands/messages is a great first PR. Error messages are
  English by default (golden tests depend on it).
- **Installer** (Inno `installer/juv.iss`): strings live in
  `[CustomMessages]` (`french.*`/`english.*`) — add a language by
  appending `Language.MessagesFile` + `mylang.Key=` lines.
- **Docs**: every canonical `.md` has a `_FR` mirror — other
  locales follow the same `_XX` suffix pattern.

If you want a language that isn't there yet, open an issue — or
better, a PR.

## Pull requests

1. Fork / branch, small focused commits.
2. Describe **why**, not what — link the issue.
3. CI (`.github/workflows/ci.yml`) must pass: matrix
   Windows/Linux/macOS.
4. One feature per PR — no drive-by refactors.

## Reporting bugs

Issue template: expected vs actual, `juv --version`, OS, minimal
`.juv` reproducer. Security problems → **not** a public issue —
see [SECURITY.md](SECURITY.md).

## Code of conduct

Everything here happens under [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
