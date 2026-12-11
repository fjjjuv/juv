# 08 — Manifeste app (packaging)

**Français** · [English](README.md)

`app.juv` + `main.juv` — le manifeste `app {}` transforme un
programme Juv en artefact installable via `juv build`.

```sh
juv run examples/08-app-manifest/main.juv   # tourne comme tout script
juv build windows --dir examples/08-app-manifest   # → .exe autonome
```

Le manifeste déclare `name`, `version`, `main` — `juv build <os>`
produit ensuite le paquet natif : `windows` (.exe), `linux` (ELF
musl x86_64+aarch64), `android` (.apk/.xapk signé), `ios` (.ipa),
`macos` (.pkg). Les toolchains (JDK, NDK, cibles musl)
s'auto-installent dans `~/.juvsdk` au besoin.

Ce que ça montre :

- `app { ... }` — le bloc manifeste, parsé dans le module
- le même `main.juv` tourne en `juv run` et dans l'exe construit
- zéro fichier de config en plus — le manifeste EST la config

Dépendances : aucune pour `juv run` ; `juv build android`
télécharge le JDK/NDK portable au premier usage.
