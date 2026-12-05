# juv_cgen

**Sortie de l'interpréteur : Juv → C → natif.** Sélectionne les
fonctions monomorphes de signature `int`, émet du C propre, compile
avec le compilateur système, charge la lib et expose un FFI
`int64_t -> int64_t`. Zéro dépendance (ne connaît que `juv_gsp`).

## Fichiers

| Fichier | Rôle |
|---|---|
| `emit.rs` | `emit_fn` : FnDef + `Sigs` → `Option<(src, Ty)>` (None = refus → interpréteur) |
| `emit_stmt.rs` | statements : return, assign, if/while, seq + `Ctx` |
| `emit_expr.rs` | expressions typées `(code, Ty)` : arith, `//` `%` `**`, comparaisons, `xs[i]` |
| `emit_call.rs` | `len(xs)` + appels croisés avec conversion d'args vers les kinds |
| `emit_vars.rs` | pré-passe : type de chaque variable (déclarations hissées) |
| `emit_for.rs` | `for v in range(..)` et `for x in xs` (listes) → for C |
| `ty.rs` | `Ty` (Int/Float/Bool/ListI/ListF), parsing de sigs, jointures |
| `build.rs` | probe `cc`/`gcc`/`clang` ; `<f>.cg.c` → `.dll` |
| `native.rs` | registre `Mutex` (LoadLibrary/GetProcAddress), `native_sig` + `call` |
| `lib.rs` | API publique |

## Sous-ensemble compilable (v2 — numérique + listes lecture seule)

Params et retours `int`/`float`/`bool`, signatures mixtes, arité
0..=8. `+ - * /` (`/` → float, sémantique Juv), `//` `fmod` `pow`
flottants, comparaisons → bool, `if`/`while`/`for`/`mut`, appels
croisés avec conversion de kinds. **ABI universelle `int64_t`** :
Float passe en bit-pattern (`juv_i2d`/`juv_d2i`), et `list<int>` /
`list<float>` voyagent comme pointeur vers un buffer
`[len:i64 | données]` alloué par l'appelant — `xs[i]`, `len(xs)`,
`for x in xs` en **lecture seule** (v0). Retour inféré par point
fixe (récursion mutuelle OK). Refus → interpréteur : str, listes
mutées/retournées/hétérogènes, `**` int, arité >8, fallthrough sans
`return`, réassignation de type changeant.

## Mesure

fib(25)×20 : **103 s interprété → 0.69 s natif (≈×150)**, compilation
gcc incluse dans le one-shot (~2.5 s). Les `*.cg.c`/`*.dll` restent
à côté du `.juv` (gitignorés).
