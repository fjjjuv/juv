# juv_cgen

**Sortie de l'interpréteur : Juv → C → natif.** Sélectionne les
fonctions monomorphes de signature numérique, émet du C propre,
compile avec le compilateur système, charge la lib et expose un FFI
`int64_t -> int64_t`. Zéro dépendance (ne connaît que `juv_gsp`).

## Fichiers

| Fichier | Rôle |
|---|---|
| `emit.rs` | `emit_fn` : FnDef + `Sigs` → `Option<(src, Ty)>` ; signature `f(int64_t* a)` si arité >8 |
| `emit_stmt.rs` | statements : return (num/liste/str), assign, if/while, seq + `Ctx` |
| `emit_expr.rs` | expressions typées `(code, Ty)` : arith, `//` `%` `**`, comparaisons, `xs[i]`, littéraux str (`c_escape`) |
| `emit_call.rs` | `len` (buffer/str via `juv_ulen`) + appels croisés (compound literal si >8) |
| `emit_vars.rs` | pré-passe : type de chaque variable (déclarations hissées) |
| `emit_for.rs` | `for v in range(..)` et `for x in xs` (listes, `list<str>` incluse) → for C |
| `emit_mut.rs` | `xs[i]=v` borné (err=1) + `xs.push(v)` (err=2 → retry Juv) |
| `ty.rs` | `Ty` : Int/Float/Bool/ListI/ListF/ListB/ListS/CStr/Void |
| `build.rs` | probe `cc`/`gcc`/`clang` ; `<f>.cg.c` → `.dll` |
| `native.rs` | registre `Mutex`, `load_and_register`, `register_foreign`, sigs |
| `native_call.rs` | dispatch FFI 0..=8 + mode tableau `f(int64_t* a)` |
| `sysdl.rs` | `LoadLibraryA`/`GetProcAddress` + `dlopen`/`dlsym` |
| `lib.rs` | API publique |

## Sous-ensemble compilable

Params et retours `int`/`float`/`bool`/`str` (`char*`), arité
illimitée (tableau au-delà de 8). `+ - * /` (`/` → float), `//`
`fmod` `pow` flottants, comparaisons → bool, `s == t` → `strcmp`,
`if`/`while`/`for`/`mut`, appels croisés. **ABI universelle
`int64_t`** : Float en bit-pattern (`juv_i2d`/`juv_d2i`), str en
`char*`, et `list<int|float|bool|str>` voyagent comme pointeur vers
un buffer `[err|len|cap|data]` alloué par l'appelant — `xs[i]`,
`xs[i]=v` (borné, négatif ajusté), `xs.push(v)` (cap → retry buffer
agrandi ×3), `len`, `for x in xs`, **retours** (`return xs` ou
`return [..]` via `juv_rb` statique). Retour inféré par point fixe
(récursion mutuelle OK). Refus → interpréteur : concat/méthodes str,
`list<str>` littéral en retour, `**` int, foreign >8, fallthrough
sans `return`, réassignation de type changeant.

## Mesure

fib(25)×20 : **103 s interprété → 0.69 s natif (≈×150)**, compilation
gcc incluse dans le one-shot (~2.5 s). Les `*.cg.c`/`*.dll` restent
à côté du `.juv` (gitignorés).
