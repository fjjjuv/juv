# juv_rt

**Les builtins.** Toutes les fonctions accessibles depuis Juv sans
import : affichage, collections, maths, I/O fichiers, temps,
introspection. Appelées par `juv_eval` via une table de dispatch.

## Fichiers

| Fichier | Rôle |
|---|---|
| `builtins.rs` | table des noms + dispatch vers les familles |
| `corefns.rs` | cœur : print/len/range/str/int/float/type/push/pop/abs/at/input/list |
| `buffns.rs` | **TMAD v0** : `buf_write`/`buf_read`/`buf_info` (voir `docs/tmad/`) |
| `rt_value.rs` / `rt_fmt.rs` | conversion et formatage des valeurs |
| `listfns.rs` | push/pop/sort/slices… sur listes `Arc<Mutex>` |
| `dictfns.rs` / `setfns.rs` | dicts, sets + algèbre ensembliste |
| `strfns.rs` | upper/lower/split/replace/strip… |
| `numfns.rs` | ord/chr/hex/bin/oct/round/floor/ceil/divmod/sqrt/sign |
| `collfns.rs` / `agg.rs` | enumerate/zip/range + sum/min/max/reverse/join |
| `iofns.rs` | read/write/append_file, read_lines, exists, env_var, sys_args, eprint, now/clock/sleep |

## Conventions

- Erreurs en français, propagées comme `EvalError` avec ligne.
- Listes mutables partagées : `Arc<Mutex<Vec<Value>>>` — `xs[i]=` vu
  par tous les alias (sémantique Python).
- Aucune dépendance : I/O via `std::fs`, temps via `std::time`.
