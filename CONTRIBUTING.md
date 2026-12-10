# Contributing to Juv

[Français](CONTRIBUTING_FR.md) · **English**

Thanks for your interest. Juv is a zero-dependency Rust workspace —
the house rules below exist to keep it that way.

## Before anything

- Read [GOVERNANCE.md](GOVERNANCE.md) (vision + decision rules) and
  [TRACKING.md](TRACKING.md) (what's open — `[ ]` items are the
  real backlog).
- Search existing issues/PRs before opening a new one.

## Setup

```bash
git clone https://github.com/fjjjuv/juv.git && cd juv
cargo build            # debug
cargo test --workspace # every test must stay green
./target/debug/juv.exe run examples/fib.juv
```

Rust **stable**, `windows-gnu` is the reference toolchain (MSVC CI
job too). No `cargo add` — **zero external dependency is a hard
rule**; std only.

## The rules that get PRs accepted

- **≤ ~150 lines per source file** — split into a submodule
  instead of growing one.
- **Error messages in French**, code comments in French where they
  explain *why*.
- New feature = **unit test + golden e2e** (`juv test tests/golden`)
  + a line in `TRACKING.md` (detail in `JOURNAL.md` for big salves).
- Docs: English file is canonical + `_FR` mirror kept in sync
  (cross-link headers at the top of both).
- Keep `cargo build` + `cargo test` green on your change.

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
