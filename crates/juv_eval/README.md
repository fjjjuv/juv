# juv_eval

**Le moteur.** Évalue le GSP : séquentiel quand il faut, parallèle
quand il peut — la causalité du graphe décide, jamais le programmeur.
C'est aussi lui qui trace les types et dispatche vers le code natif.

## Fichiers

| Fichier | Rôle |
|---|---|
| `eval_stmt.rs` | statements + `call_func` (trace, déopt, dispatch natif) |
| `eval_expr.rs` | expressions + parallélisme (`eval_par`) |
| `eval_class.rs` / `closures.rs` / `hofs.rs` | POO, fermetures, map/filter/… |
| `eval_comp.rs` / `eval_slice.rs` | compréhensions, slices |
| `imports.rs` / `imports_resolve.rs` | `import "f.juv"` (même graphe) |
| `binop.rs` | sémantique des opérateurs (int/int→float, //, %…) |
| `pool.rs` | pool de threads global (workers dormants, fallback inline) |
| `traces.rs` | registre de signatures + cristal (C9 déopt douce) |
| `cgen.rs` | `crystal_codegen` : choisit + compile les fns monomorphes |
| `value.rs` | `Value`, `FnDef`, BoundFn |
| `session.rs` | REPL : graphe cumulatif, état persistant |
| `env.rs` / `rt.rs` / `error.rs` | scopes, runtime, `EvalError` |
| `foreign.rs` | `foreign "lib"` FFI C dynamique → `Value::Builtin` |
| `pybridge.rs` | `foreign "python:mod"` → subprocess `python -c` (M7) |
| `json.rs` / `json_parse.rs` / `json_coll.rs` | JSON zéro-dépendance (marshal args, parse résultats) |
| `pyconv.rs` | `Json` → `Value` selon `-> ty` (`any` = auto) |

## Mécanismes

- **Parallélisme causal** : un appel dont les args sont indépendants
  peut s'évaluer sur des workers (`init_parallelism`, budget global).
  Saturation → exécution inline (jamais de deadlock).
- **Cristallisation** : `record_call` mémorise `f: int,int → int`.
  Monomorphe = compilable (E2). Signature inconnue → `[déopt]` +
  repli interprété + trace élargie (re-cristallisation, C9).
- **TCO (C6)** : `return f(..)` vers soi-même = trampoline dans
  `call_func` (`Flow::TailCall`, pile `rt.cur_fns`) — récursion
  terminale sans croissance de pile.
- **Contrats + state (M6)** : `requires:`/`ensures:`/`state:` en
  tête de `def` — pré/postconditions vérifiées (falsy → erreur FR),
  `result` lié ; `state` = env persistant par fn (init au 1er appel).
- **Pont Python (M7 v0)** : `foreign "python:mod": f() -> ty` —
  subprocess JSON via stdin/stdout (anti-injection : noms validés) ;
  `python:builtins` pour `sorted`/`len`/… ; spawn par appel ~30 ms.
- **Garde-fous** : profondeur d'appels bornée (pile 64 Mo),
  erreurs en français avec ligne.
