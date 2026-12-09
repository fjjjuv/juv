# Juv workspace crates

**[Français](README_FR.md)** · English

7 crates, ~60 300 lines of Rust total. Each crate has its own
`README.md` for internals; source files are capped at 150 lines
(split into sub-files when exceeded).

| Crate | Lines | Role |
|---|---|---|
| `juv_syntax` | ~2 360 | Lexer + parser + AST — turns `.juv` text into syntax trees |
| `juv_eval` | ~14 900 | Tree-walk interpreter + VM — runs programs, hooks, `AppSession` |
| `juv_rt` | ~5 430 | Runtime builtins registry (strings, lists, fs, net, tensors…) |
| `juv_gsp` | ~2 830 | GSP kernel — reactive/parallel graph scheduler |
| `juv_cgen` | ~6 810 | Codegen helpers (C emission, launcher shells) |
| `juv_cli` | ~19 130 | `juv` binary — run/test/repl/build pipelines (apk, ipa, ELF, exe) |
| `juv_ffi` | ~165 | `libjuv` C ABI + JNI bridge (`com.juv.runtime.JuvBridge`) |

Build: `cargo build` (Windows-gnu toolchain). Test:
`cargo test --workspace` + `juv test tests/golden`.
