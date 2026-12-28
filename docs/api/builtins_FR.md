# API — builtins Juv (référence)

Surface des fonctions natives, par domaine. Toutes sont résolues
sans import ; erreurs en français. `p` = pointeur brut (`Int` —
ABI i64, utilisable tel quel par `foreign`).

## Noyau

| Builtin | Rôle |
|---|---|
| `print(…)`, `input()` | I/O console |
| `len(x)`, `range(n)`, `enumerate(l)`, `zip(a,b)`, `sorted(x)` | itération (`sorted` aussi sets/dicts/chaînes) |
| `str/int/float/type(x)`, `list(x)`, `set(x)` | conversion + introspection |
| `push/pop/get/del/at/has/keys/values/items` | listes & dicts |
| `append/insert/remove/extend/sort/count`, `pop(l[,i])` `pop(d,k[,def])` | méthodes de liste à la Python |
| `clear(c)`, `copy(c)` | vide en place / copie superficielle (list/dict/set ; scalaire → identité) |
| `sum/min/max/abs`, `reverse`, `join(l, sep)` | agrégation (`xs.reverse()` mute en place) |
| `map/filter/reduce/any/all` | HOF |
| `upper/lower/split/strip/lstrip/rstrip/replace` | chaînes |
| `startswith/endswith/find/count` | recherche chaîne (`find` → index ou -1) |
| `round(x[,n])`, `floor/ceil` | arrondi — 2e arg = décimales |
| `wadd/wsub/wmul` | arith i64 **wrapping** (constantes LCG/PRNG/hash) |
| `sin cos tan asin acos atan atan2 exp expm1 log log2 log10 log1p hypot cbrt pow` | maths sur floats |
| `ord/chr/hex/bin/oct`, `band bor bxor bnot shl shr ushr` | int/char + ops bit |
| `isinstance(x, t)` | classes utilisateur **et** noms builtins `int str float list dict set bool fn module class object` (ou une liste) |
| `getattr/setattr/hasattr` | champs d'objets — `hasattr(v,"m")` sur valeurs builtin teste le sucre `v.m()` |
| `super()`, `staticmethod` | vue classe-mère (méthodes) + décorateur sans `self` |
| `now/clock`, `sleep(n)` — n = **secondes** entières (float refusé), `cwd()`, `exit([code])`, `env_var(k[,def])` | temps + processus |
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

`jsearch(s, re)` = `String.search` JS : `re` est une **regex**
(pas une sous-chaîne) → index du premier match ou −1.
`jreplace(s, re, rep)` et `jreplaceall` partagent l'ordre
`(s, re, rep)`.

## Shim Rust (`r*`) — X1

`rprintln/rprint/reprintln/reprint/rformat/rassert/rpanic/rdbg/
runwrap/rerr/risok`, `cprintf` (C).

## Shm zéro-copie (T1 + M5)

| Builtin | Rôle |
|---|---|
| `shm_init(nom, cellules)` | crée/attache un segment nommé |
| `shm_put(nom, i, v)` / `shm_get(nom, i)` | **cellule** i64 seule — sur un offset de bloc, `shm_get` rend la cellule d'en-tête `[len]`, pas les données (`shm_getlist`/`shm_get_t` pour la charge) |
| `shm_put(nom, off, xs)` / `shm_getlist(nom, off)` | bloc liste int `[len|data…]` zéro-sérialisation |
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
lift/lower). Les exceptions sont **partielles** : un module dont
la section Tag suit Global est refusé (`Tag section must appear
before Global`) — ordre plus strict que le spec n'exige.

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

## Tâches masquées (DX) — un appel = une tâche verbeuse

| Builtin | Rôle |
|---|---|
| `basename/dirname/extname` | composants de chemin |
| `join_path(a, b, …)` | chemin portable (séparateur OS) |
| `mkdir/rm/cp/mv` | dossiers récursifs, copie, déplacement cross-fs |
| `ls(pat)` | entrées de dossier — glob `*`/`?` maison |
| `walk(dir[, pat])` | `os.walk` — `[dos, [sous-dos], [fichiers]]` par niveau, récursif |
| `is_dir` | test dossier |
| `csv_read/csv_write` | CSV (guillemets/`""`, delim opt.) → `list<list>` |
| `run_cmd(exe, [args])` | spawn → `{out, err, code}` (sans shell) |
| `sh("cmd")` | idem via le shell OS (`cmd /C` / `sh -c`) |
| `date()/fmt_time(ts)` | ISO UTC `YYYY-MM-DD HH:MM:SSZ` |
| `read_stdin()` | tout le flux stdin → str |
| `pmap(f, xs)`/`pfilter` | map/filter sur le pool M2 — **ordre préservé** |
| `retry(f, n[, delay])` | n tentatives ; `f` reçoit le n° d'essai, **base 0** (`f(0)` en premier) |
| `timeout(f, ms)` | deadline coopérative (appels + boucles + back-edges VM) — `sleep`/`run_cmd` interrompus (run_cmd tué) |
| `memoize(f)` | closure emballée à cache (`Value::Closure(Memo)`) |
| `http_get/http_post` | → `{code, body}` — `wininet.dll`/`libcurl` dlopen |

## Permissions & filaire (M9.3)

`has_permission(n)`/`ask_permission(n)` — routeur par OS :
sur desktop, libre (`stockage`, `reseau`, `notifications`,
`serial`, `usb`) → `true`, gatée (`camera`, `micro`, `gps`,
`gps_background`, `bluetooth`) → `false` honnête ; permission
inconnue → erreur nommée. Sous Android, la `JuvActivity`
générée demande au démarrage chaque perm déclarée et écrit
les noms juv accordés dans `{app}/.juv_perms` — les deux
builtins lisent cet état réel (`ask_permission` : la
re-demande en cours d'app n'est pas câblée, il rend la
réponse du démarrage).

`wired_open(port)` (`"COM3"`→`\\.\COM3`, `/dev/ttyUSB0`) →
handle int ; `wired_write(h, s)`, `wired_read(h[, n])`,
`wired_close(h)` — série/USB via les fichiers OS.

Cycle de vie : `def on_start()` est appelé par le lanceur avant
le corps du module (`on_pause`/`on_resume` : lanceurs mobiles).

## Packaging (M9)

`juv build windows|linux|macos|android|ios [dir]` — lit
`dir/app.juv` (bloc `app {}` littéral, zéro code exécuté),
scanne le projet multi-langages (garde-fou collisions), génère
`AndroidManifest.xml`/`Info.plist`, produit sur l'OS hôte un
**exe auto-extractible** (payload `JUVAPP1` en queue lu au
démarrage → extraction `.juvapp-<pid>/` → run). Mobile : projet
gradle **complet** (`JuvActivity.java` : `requestPermissions`
du manifeste, cycle de vie → hooks Juv, USB OTG `UsbManager`)
ou `.app`+`AppDelegate.swift` générés — abstention nommée sans
SDK/Xcode. `juv dev` : probe `adb` + message nommé.

## Interop

`foreign "lib|py:mod|node:mod|wasm:f|java:C|dotnet:C|ruby:…|php:…"
: f(…) -> ty` — couches d'ABI : C-ABI, workers persistants,
hôte wasm maison, JVM/.NET/BEAM. Marshalling : int/bool/float/
str/list/struct-ptr ; `p` = pointeur brut transmis tel quel.

`foreign` ne déclare que des **fonctions** — une variable
étrangère (`pi -> float`) est refusée au parse (`expected
LParen`). Lire les constantes via un getter (`_ -> float`) ou les
inliner en Juv.
