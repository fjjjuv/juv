# Juv Wiki — complete guide & troubleshooting

**English** · [Français](WIKI_FR.md) · [README](README.md) · [Docs index](docs/INDEX.md)

Everything you need to install, run, build apps, set up your editor,
and fix every known issue — nothing else to download.

---

## 1. Install & run

One installer per OS — all on the Releases page:

| OS | Package | How |
|---|---|---|
| Windows | `Juv-Setup-0.1.5.exe` | GUI wizard (license → PATH → IDE setup) |
| Windows | `juv.exe` | standalone binary, zero install |
| Linux | `juv-0.1.5-linux-x86_64.tar.gz` / `-aarch64` | `tar -xzf` + `sh install.sh` |
| Debian/Ubuntu | `juv_0.1.5_amd64.deb` / `_arm64.deb` | `sudo dpkg -i` → `juv` in `/usr/local/bin` |
| macOS | `juv-0.1.5-macos-universal.tar.gz` + `Juv-0.1.5.pkg` | built by `juv-release.yml` on the macos-14 runner (pkgbuild/lipo — macOS-only tools) |

`install.sh` is the universal POSIX installer (Linux+macOS):
extracts `juv` to `~/.local/bin` and writes PATH into
`.profile`/`.bashrc`/`.zshrc` — like rustup/deno. `.deb` is a real
package (postinst symlinks `/usr/bin/juv`). The release workflow
`.github/workflows/juv-release.yml` builds linux+macos packages on
tag push / manual run and uploads every asset.

**No runtime, no deps** needed to run `.juv` programs. Rebuild the
Windows installer: `ISCC.exe installer/juv.iss` → `dist/`; `.deb`:
`sh installer/mk_deb.sh <juv> amd64` (works on Windows — `ar`+`tar`).

```bash
juv run file.juv           # default VM engine
juv run --seq file.juv     # sequential engine
juv run --no-vm file.juv   # tree-walk engine
juv repl                   # interactive loop
juv test tests/golden      # 17 golden suites
juv update                 # check for a newer release
juv update --apply         # download & swap juv.exe in place
```

### What Juv does on its own — zero manual steps

| Trigger | Juv handles automatically |
|---|---|
| Inno installer | adds to user **PATH** + broadcasts `WM_SETTINGCHANGE`, runs `juv ide`, drops `examples\` |
| `install.sh` | detects OS + arch → `~/.local/bin/juv` + PATH line in `.profile`/`.bashrc`/`.zshrc` (idempotent) |
| `juv ide` | installs the extension in **every detected IDE** (Devin/VS Code/Windsurf/Cursor/VSCodium) **without touching any global setting** — `juv ide --remove` uninstalls it **and** strips the legacy `"workbench.iconTheme": "juv-icons"` left by older versions |
| `juv run` (≤1×/24 h) | silent version check via the public gist → one yellow line if newer; flag `~/.juv/update.flag` shared with the IDE extension |
| `juv build android` | cmdtools + platform + build-tools + NDK → `~/.juvsdk` ; **JDK Temurin 21** → `~/.juvsdk/jdk` ; `rustup target add aarch64-linux-android` |
| `juv build linux` | `rustup target add` musl x86_64 **+** aarch64 auto |
| `juv test` | every run enriches `<f>.gspdb` — the crystal learns real signatures, next `run` compiles natively |

### Keeping Juv up to date

`juv update` reads `latest.json` from a **public gist** (the repo stays
private — only the version banner is public). Once every 24 h, `juv run`
also checks silently and prints one discreet line if a release is newer —
never blocking (cache: `~/.juv/update.flag`).

- `juv update --apply` downloads the new `juv.exe` and replaces the
  running binary atomically (old one kept as `juv.old.exe`, rollback on
  failure). On a private repo the download authenticates with your
  `git` credential-manager token.
- Prefer a clean reinstall? The Inno Setup installer of the new release
  upgrades in place (same AppId).

## 2. Editor setup — `juv ide`

```bash
juv ide        # installs icon+syntax into every detected IDE
```

Detects `.vscode`, `.windsurf`, `.devin`, `.cursor`, `.vscodium`,
`.vscode-oss`, `.windsurf-next` — extension files are embedded in
the binary, zero download. `juv ide` **never writes to
`settings.json`** — the `.juv` file icon comes from
`languages[].icon` and works with any icon theme;
`juv ide --remove` uninstalls from every IDE **and** strips a
leftover `"workbench.iconTheme": "juv-icons"` (the Inno
uninstaller calls it too). Want a dedicated explorer icon?
Associate `*.juv` in a complete icon theme, e.g. Material Icon
Theme:

```json
"material-icon-theme.files.associations": {
  "*.juv": "../../icons/juv-icon.svg"
}
```

Only step left:

`Ctrl+Shift+P` → `Developer: Reload Window`

A **▶ Run button** appears in the editor title bar on any `.juv`
(and in the explorer right-click) — one click saves the file and
runs `juv run <file>` in a built-in terminal, like the Python
extension. Command id: `juv.run`.

The extension also checks for Juv updates **once a day** when a `.juv`
file opens — same shared flag `~/.juv/update.flag` as the CLI, so a
day's check serves both. If a newer release exists it proposes
« Mettre à jour » → runs `juv update --apply` in a terminal (or opens
the release page when `juv` isn't on PATH).

## 3. Build apps — `juv build <target>`

Needs `app.juv` in the app dir (syntax: `key = value`):

```juv
app {
    name = "Ma_Calculette"
    id = "com.juv.calc"
    version = "1.0"
    main = "src/main.juv"
    ui = "native"
    perms = ["network", "storage"]
}
```

| Command | Produces | Needs |
|---|---|---|
| `juv build windows` | self-extracting `.exe` | nothing |
| `juv build linux` | musl ELF x86_64 **+** aarch64 | rustup musl targets |
| `juv build android` | signed `.apk` **+** `.xapk` | JDK (Temurin 21) + SDK/NDK + rust target all auto → `~/.juvsdk` |
| `juv build ios` | unsigned `.ipa` + CI workflow | signed `.ipa` via free `macos-14` GitHub runner |

App can live in **any folder** — the juv workspace is auto-detected
from the binary location (`JUV_WS` env var overrides).

## 4. Language cheat-sheet

`def f(x):` · `mut x` · `lambda x: expr` · implicit return ·
`match x: case [a,"+",b]:` · `try:/except e:/finally:` · `raise` ·
f-strings `f"{expr}"` · `class P: def init(self,...)` ·
`x in d`, `len(x)`, `for k,v in d:`

DX builtins (one call = one masked task): `basename dirname extname
join_path mkdir rm cp mv ls is_dir csv_read csv_write` ·
`pmap pfilter retry timeout memoize` · `run_cmd sh date fmt_time
read_stdin` · `http_get http_post` · `jparse jstr` ·
`has_permission ask_permission` · `wired_open/read/write/close` ·
hooks `on_start on_pause on_resume on_usb`.

## 5. Troubleshooting — every known issue + fix

| Symptom | Cause | Fix |
|---|---|---|
| `unreadable — app.juv requis` | not in app dir | cd into the folder containing `app.juv` |
| `manifeste: '=' attendu` | manifest syntax | use `name = "x"` (with `=`), not `name "x"` |
| `cargo could not find Cargo.toml` | build run from app dir | fixed — workspace auto-detected; else set `JUV_WS` |
| NDK `.cmd` linker fails | spaces in project path | fixed — `clang.exe` + `--target=` used directly |
| javac: `cannot find symbol Manifest` | permission import | fixed — fully-qualified `android.Manifest.permission.*` |
| d8: `class file version 65` | JDK21 emits v65 | fixed — javac runs `--release 11` |
| `aapt add` can't open apk | relative path + cwd | fixed — apk passed by file_name (cwd=jb) |
| `.ipa` unreadable | bad ZIP central header | fixed in `zipw` (3×u16+u32) |
| aarch64 build fails `*const i8` | `c_char` differs | fixed — unified `c_char` |
| `Accès refusé` on rebuild | old `juv.exe` still running | `taskkill //PID <pid> //F` |
| musl link: `lld` not found | wrong binary | fixed — uses rustup `rust-lld` |
| musl link: `-ldl` missing | no libdl.a self-contained | fixed — empty `!<arch>` archives in `~/.juvsdk/compat` |
| No `.juv` icon in IDE | extension not installed | `juv ide` + Reload Window (icon via `languages.icon`); explorer icon → associate `*.juv` in your icon theme |
| `.ipa` unsigned | `codesign`/Xcode absent | expected — run generated `juv-ios.yml` GitHub workflow |
| `sdkmanager` clash | two parallel installs | fixed — sequential install in `~/.juvsdk` |
| `juv dev` does nothing | `adb` absent | install platform-tools (sdkmanager can) |

## 6. Repo hygiene

Files ≤150 lines (split beyond) · zero external deps · error
messages in English by default (`juv lang fr` for French) · commits only as `fjjjuv` · tests: `cargo test --workspace`
+ `juv test tests/golden` (17/17 incl. `full.juv` covering the whole
language identically on 3 engines).
