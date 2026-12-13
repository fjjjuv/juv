# Security Policy — Juv

[Français](SECURITY_FR.md) · **English**

## Supported versions

| Version | Supported |
|---|---|
| latest release (`juv update` target) | ✅ |
| anything older | ❌ — upgrade first |

Only the newest release gets fixes; the updater (`juv update`) is the
patch channel. The current supported version is published live at
[`latest.json`](https://gist.github.com/fjjjuv/c4f857b160531867ff54364cb45ce685#file-latest-json)
— the same JSON the updater reads.

## Reporting a vulnerability

**Do not open a public issue.** Report privately:

1. **Preferred** — GitHub *Security → Report a vulnerability*
   (private advisory on this repo), or
2. DM **fjjjuv** on GitHub.

Include: affected version (`juv --version`), OS, impact assessment,
and a minimal reproducer or proof of concept. You will get an
acknowledgement as soon as possible, a severity call, and a fix or a
documented decision. Credit in the release notes unless you prefer
anonymity.

## Scope notes — what is and isn't a bug

`juv` is a **programming language toolchain that executes code by
design**: `juv run` compiles and runs arbitrary `.juv` programs with
full user privileges, the `foreign`/`import` bridges (dlopen, Python,
JS, C…) intentionally load native code, and `juv build` produces
executables. *"This .juv program can do X on my machine"* is expected
behavior — like Python or C.

**In scope**: supply-chain/installer issues (tampered release assets,
PATH hijack by the installer, unsafe defaults), privilege escalation
*beyond* the documented model (e.g. `juv ide` writing outside IDE
config dirs, installer touching system locations), sandbox/quiet
failure bugs that corrupt user data (settings.json, `.gspdb`), secrets
leaked into logs or binaries.

**Out of scope**: a `.juv` program doing what it's told, theoretical
hardening ideas without a PoC, vulnerabilities in user-installed
toolchains (Android SDK, rustup, JDK) or in the IDEs themselves.
