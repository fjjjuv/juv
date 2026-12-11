# 08 — App manifest (packaging)

[Français](README_FR.md) · **English**

`app.juv` + `main.juv` — the `app {}` manifest is how a Juv
program becomes an installable artifact via `juv build`.

```sh
juv run examples/08-app-manifest/main.juv   # runs like any script
juv build windows --dir examples/08-app-manifest   # → standalone .exe
```

The manifest declares `name`, `version`, `main` — `juv build <os>`
then produces the native package: `windows` (.exe), `linux` (ELF
musl x86_64+aarch64), `android` (signed .apk/.xapk), `ios` (.ipa),
`macos` (.pkg). Toolchains (JDK, NDK, musl targets) self-install
into `~/.juvsdk` when needed.

What it shows:

- `app { ... }` — the manifest block, parsed as part of the module
- the same `main.juv` runs in `juv run` and inside the built exe
- zero extra config files — the manifest IS the build config

Dependencies: none for `juv run`; `juv build android` fetches the
portable JDK/NDK on first use.
