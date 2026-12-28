# Releasing Juv

[Français](RELEASING_FR.md) · **English**

Everything downstream — the website, the README/WIKI download
links, `juv update`, the Homebrew tap — is **automatic**. This file
is the contract that keeps it that way. Read it before changing
anything about releases, asset names, or the release workflow.

## The release ritual — one command

```bash
# 1. bump `version` in Cargo.toml, commit, push to main
# 2. then:
sh installer/release.sh [notes.md]
```

`installer/release.sh` does **everything**: guards (clean tree,
synced with origin) → Windows + Linux-musl builds → Inno Setup
installer → `.tar.gz`/`.run`/`.deb` packages → tag `vX.Y.Z` +
push → GitHub release → uploads **all** assets → updates the
`latest.json` gist (`juv update` channel) → reinstalls locally.
It is idempotent — safe to re-run.

The `vX.Y.Z` tag always points at a **GitHub-signed merge
commit** (the release page shows « Verified »): `release.sh`
creates a `release/vX.Y.Z` branch carrying the notes
(`docs/releases/vX.Y.Z.md`), opens a PR and merges it through
the API — only commits produced on GitHub's side (web-flow key
B5690EEEBB952194) are signed; a `git tag` pushed over a local
commit never is. Do not tag by hand.

Then the GitHub workflow `release-packages` (triggered by the tag
push) adds the **macOS** assets (`.pkg` + `.tar.gz`, arm64 &
x86_64), refreshes the gist, and bumps the version in
`README.md`, `README_FR.md`, `WIKI.md`, `WIKI_FR.md` — pushed back
to `main` automatically.

The website (juv.exiuslab.com) needs **zero action**: `release.js`
fetches `releases/latest` on every page view and rewrites every
download link, badge, and version mention. If the GitHub API is
unreachable it silently falls back to the previous release — old
assets are never deleted, so nothing ever 404s.

## Asset naming contract — DO NOT rename

`release.js` and the README links match assets by name pattern
(`<family>-<version>-<platform>.<ext>`). Keep these exact forms:

| Asset | Produced by |
|---|---|
| `juv.exe` | release.sh (raw Windows binary, unversioned) |
| `Juv-Setup-X.Y.Z.exe` | release.sh → Inno Setup (local build) |
| `install.sh` | release.sh uploads `installer/install.sh` |
| `juv-X.Y.Z-linux-x86_64.run` / `-aarch64.run` | release.sh → `mk_run.sh` |
| `juv-X.Y.Z-linux-x86_64.tar.gz` / `-aarch64.tar.gz` | release.sh |
| `juv_X.Y.Z_amd64.deb` / `juv_X.Y.Z_arm64.deb` | release.sh → `mk_deb.sh` |
| `juv-X.Y.Z-macos-arm64.tar.gz` / `.pkg` | workflow `macos` job |
| `juv-X.Y.Z-macos-x86_64.tar.gz` / `.pkg` | workflow `macos` job |

Notes:

- `juv.exe`, `install.sh` are **unversioned** → eternal URLs.
- Everything else embeds the semver. The matching regex tolerates
  any `X.Y.Z`, so bumping versions is safe; **renaming the
  pattern** (e.g. `juv-windows-setup.exe`) silently breaks the
  site links and the README.
- If a `.run`/`.deb`/`.pkg` asset is missing from a release, the
  site simply keeps pointing at the previous version — graceful
  degradation, never a 404.

## Homebrew tap

`fjjjuv/homebrew-juv` (`Formula/juv.rb`) pins version + sha256 of
the `.tar.gz` assets. If the `HOMEBREW_TOKEN` secret is set, the
workflow bumps it automatically; otherwise update it manually —
`brew bump` needs the new URL **and** the sha256 of each
`.tar.gz` asset (`shasum -a 256`).

**sha256 pitfall**: the workflow's linux job re-uploads its own
builds (`--clobber`) → live `.tar.gz` ≠ local `dist/` (different
digest). Always compute sha256 on the **live** assets downloaded
from the release, once `release-packages` has finished — never
from `dist/`.

## Manual steps checklist (per release)

- [ ] Version bumped in `Cargo.toml`, committed, pushed.
- [ ] `sh installer/release.sh` run to completion (green output).
- [ ] Wait for the `release-packages` workflow → macOS assets +
      README/WIKI bump commit appear.
- [ ] If no `HOMEBREW_TOKEN`: bump `Formula/juv.rb` by hand.
- [ ] Verify: `https://juv.exiuslab.com/installer` shows the new
      version badge within seconds; download one asset to confirm.

## If something looks wrong

- Site still shows old version → GitHub API hiccup or rate
  limit; it self-heals on next visit. Check `release.js` in the
  `juv-site` repo.
- README links 404 → `release-packages` → job `readme` failed;
  check Actions logs.
- `juv update` says up-to-date wrongly → gist job skipped:
  `GIST_TOKEN` secret missing/expired (release.sh covers it
  locally anyway).
