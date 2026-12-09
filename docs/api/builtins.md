# API — builtins Juv (référence)

Surface des fonctions natives, par domaine. Toutes sont résolues
sans import ; erreurs en français. `p` = pointeur brut (`Int` —
ABI i64, utilisable tel quel par `foreign`).

## Noyau

| Builtin | Rôle |
|---|---|
| `print(…)`, `input()` | I/O console |
| `len(x)`, `range(n)`, `enumerate(l)`, `zip(a,b)`, `sorted(l)` | itération |
| `str/int/float/type(x)`, `list(x)` | conversion + introspection |
| `push/pop/get/del/at/has/keys/values/items` | listes & dicts |
| `sum/min/max/abs`, `reverse`, `join(l, sep)` | agrégation |
| `map/filter/reduce/any/all` | HOF |
| `upper/lower/split/strip/lstrip/rstrip/replace` | chaînes |
| `startswith/endswith/find/count` | recherche chaîne |
| `isinstance/getattr/setattr/hasattr` | objets |
| `now/clock/sleep` | temps |
| `add/discard/union/inter/diff` | sets |
| `buf_write/buf_read/buf_info` | buffers bruts |
| `refondre(f)` | trace + cristal natif (M4) |
| `capable(cap, n, specs)` | PPS — appel par capacité (I-4) |

## Shim JS (`j*`) — X1

`jget/jdel/jset/jadd/jtypeof` (accès agnostique `o.k`),
`jstype/jnum/jparse/jstr/jint/jpint/jradix/jfixed`,
`jseq/jsplice/jfill/jlindex/jmath/jrest/jrep1/jshift/junshift/jtype`,
regex maison `jre_new/jre_test/jre_exec/jre_all/jmatch/jmatchall/
jsearch/jreplace/jreplaceall/jsplit`, générateurs `jgen/jnext/
jvalues`, symboles `jsym/jsym_for/jsym_key`, `lget/lset`.

## Shim Rust (`r*`) — X1

`rprintln/rprint/reprintln/reprint/rformat/rassert/rpanic/rdbg/
runwrap/rerr/risok`, `cprintf` (C).

## Shm zéro-copie (T1 + M5)

| Builtin | Rôle |
|---|---|
| `shm_init(nom, cellules)` | crée/attache un segment nommé |
| `shm_put/get(nom, i, v)` | cellule i64 ou bloc `[len|data]` |
| `shm_put/getlist` | bloc liste int zéro-sérialisation |
| `shm_put_t(nom, off, tensor)` | bloc typé `['TM'|dtype|ndim|dims|data]` |
| `shm_get_t(nom, off)` | relit la liste imbriquée (auto-descriptif) |
| **`shm_tptr(nom, off)`** | **pointeur brut sur les données — `foreign` indexe dans le segment, zéro copie** |
| **`shm_tinfo(nom, off)`** | `[dtype, ndim, dims…]` pour borner `p` |
| `shm_refs/free/close` | refcount + libération |
| `shm_sweep(nom)` | réclame les refs des pids morts |

## Wasm hôte (T2)

`wasm_read/write(path, off, …)` mémoire de l'instance cachée,
`wasm_setg` global, `wasm_imp` import stub. `foreign "f.wasm"`
et composants `0x0d` routés vers l'hôte maison (MVP + post-MVP +
exceptions + Component Model v0 : `with`, instances, canon
lift/lower).

## Bignum exact (M8)

`big_add/sub/mul/div/rem/cmp`, `big(p)` conversion, `reshape`,
`bigf*` (fractions exactes).

## Tenseurs + GPU Vulkan (M8/T4)

| Builtin | Rôle |
|---|---|
| `n_tensor/n_shape/n_get/n_set` | tenseur f64/i64 n-dim |
| `n_add/n_mul/n_dot/n_sum` | elementwise + réduction arbre (Vulkan SPIR-V / CUDA PTX / Metal MSL / OpenCL f64 où dispo, fallback CPU) |
| `n_add32/n_mul32/n_sum32` | **f32 opt-in** — arrondi f32 des deux côtés (GPU vérifié GeForce 210) |
| `n_add_async/n_mul_async` | submit + jeton (fence Vulkan / immédiat CPU) |
| `n_await(jeton)` | attente — jeton consommé, erreur nette sinon |
| `gpu_probe/gpu_device` | backend GPU dispo (auto : Vulkan→CUDA→Metal→OpenCL) + nom |

`JUV_GPU=off` désactive tout GPU ; `JUV_GPU=vulkan|cuda|metal|opencl`
(liste à virgules admise) n'autorise que ces backends — l'ordre
auto est conservé entre eux. `JUV_GPUDEBUG=1` affiche le probe.

## Interop

`foreign "lib|py:mod|node:mod|wasm:f|java:C|dotnet:C|ruby:…|php:…"
: f(…) -> ty` — couches d'ABI : C-ABI, workers persistants,
hôte wasm maison, JVM/.NET/BEAM. Marshalling : int/bool/float/
str/list/struct-ptr ; `p` = pointeur brut transmis tel quel.
