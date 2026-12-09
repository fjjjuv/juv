# Crates du workspace Juv

[English](README.md) · **Français**

7 crates, ~60 300 lignes de Rust au total. Chaque crate a son propre
`README.md` pour les détails internes ; les fichiers source sont
limités à 150 lignes (scindés en sous-fichiers au-delà).

| Crate | Lignes | Rôle |
|---|---|---|
| `juv_syntax` | ~2 360 | Lexer + parseur + AST — transforme le `.juv` en arbres |
| `juv_eval` | ~14 900 | Interpréteur + VM — exécute les programmes, hooks, `AppSession` |
| `juv_rt` | ~5 430 | Registre des builtins (strings, listes, fs, net, tenseurs…) |
| `juv_gsp` | ~2 830 | Noyau GSP — ordonnanceur de graphe réactif/parallèle |
| `juv_cgen` | ~6 810 | Helpers codegen (émission C, shells lanceurs) |
| `juv_cli` | ~19 130 | Binaire `juv` — run/test/repl/pipelines build (apk, ipa, ELF, exe) |
| `juv_ffi` | ~165 | ABI C `libjuv` + pont JNI (`com.juv.runtime.JuvBridge`) |

Build : `cargo build` (toolchain windows-gnu). Test :
`cargo test --workspace` + `juv test tests/golden`.
