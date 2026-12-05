# juv_cgen

**Sortie de l'interpréteur : Juv → C → natif.** Sélectionne les
fonctions monomorphes de signature `int`, émet du C propre, compile
avec le compilateur système, charge la lib et expose un FFI
`int64_t -> int64_t`. Zéro dépendance (ne connaît que `juv_gsp`).

## Fichiers

| Fichier | Rôle |
|---|---|
| `emit.rs` | `emit_fn` : FnDef + prédicat `known` → `Option<String>` (None = refus → interpréteur) |
| `emit_stmt.rs` | statements : return, assign mut, if/while, for-range, appels |
| `emit_expr.rs` | expressions int : arithmétique, comparaisons, calls, `juv_fdiv` |
| `build.rs` | probe `cc`/`gcc`/`clang` ; `<f>.cg.c` → `.dll` |
| `native.rs` | registre `Mutex` (LoadLibrary/GetProcAddress), `native_call`, `register_natives` |
| `lib.rs` | API publique |

## Sous-ensemble compilable (v0)

`int` partout : `+ - *` `%` `//` comparaisons `if`/`while`/`for range`
`mut` retours `f(...)` directs vers fns connues.
**Exclus** : `/` (int/int→Float en Juv), floats, str, listes, effets —
tout refus tombe sur l'interpréteur (fallback C9).

## Mesure

fib(25)×20 : **103 s interprété → 0.69 s natif (≈×150)**, compilation
gcc incluse dans le one-shot (~2.5 s). Les `*.cg.c`/`*.dll` restent
à côté du `.juv` (gitignorés).
