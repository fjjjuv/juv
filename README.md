# Juv

**Un langage — et un méta-langage — universel.**

Juv vise une chose simple à dire, immense à construire : **écrire une
fois, dans une syntaxe aussi naturelle que Python, et orchestrer tous
les langages du monde depuis un seul écosystème** — C, C++, Rust,
Python, JavaScript, TypeScript, Go, Zig, Java, Kotlin, C#, Swift, Ruby,
PHP, Lua, R, Julia, Scala, Haskell, OCaml, Elixir, Erlang, Dart,
Fortran, Assembleur, WebAssembly, SQL, CUDA/GPU — avec **partage de
mémoire zéro-copie** entre les runtimes.

Juv est écrit en Rust, **sans aucune dépendance externe**. Le binaire
`juv` fait tout : parser, exécuter, optimiser, tracer, compiler.

```bash
juv run examples/fib.juv          # exécute
juv trace examples/fib.juv        # observe les types réels
juv run examples/fib.juv          # + .gspdb → fonctions chaudes en C natif
juv graph examples/fib.juv        # inspecte le graphe
cargo test --workspace            # la suite complète
```

## La vision

- **Ultra-simple à écrire** : syntaxe claire, indentation, `mut`
  explicite, erreurs lisibles en français. Aussi accessible que Python.
- **Ultra-puissant sous le capot** : le programme est abaissé dans un
  **graphe sémantique persistant** (GSP — hash-consé, content-addressed,
  e-classes). Le moteur y trouve seul la causalité → **parallélisme
  automatique** ; il observe les types réels → **cristallise les
  fonctions chaudes en code natif**. Le graphe est persistant,
  inspectable (`juv graph`), réécrivable — la fondation d'une
  compilation multi-niveaux (AOT livré ; JIT/LLVM, IR orientée
  tenseurs/polyèdres et approche neuro-symbolique sur la trajectoire).
- **Universellement interopérable** : pas un connecteur bricolé par
  langage, mais une **architecture par couches d'ABI universelles** —
  `foreign`/`import` masquent le runtime sous-jacent à l'utilisateur.
- **Pour créer ET migrer** : projet neuf (web, mobile, serveur, IA,
  embarqué/hardware) ou évolution d'un code existant — on appelle
  l'existant via `foreign`, puis les points chauds basculent en Juv
  natif dès que les traces le permettent.

## Interop : architecture par couches

Chaque couche d'ABI universelle ouvre une **famille entière** de
langages — pas besoin d'un pont par langage :

| Couche | Langages couverts | Statut |
|---|---|---|
| **ABI C / bibliothèques natives** (`.so`, `.dll`, `.dylib`) | C, C++, Rust, Zig, Go, Fortran, Nim, D, Swift, .NET natif… | **livré** — `foreign "lib.dll": f(a,b) -> int` |
| **Workers runtimes dynamiques** (process persistant + objets distants) | Python (tout pip installé), Node.js (tout npm, natifs `node:`) | **livré** — `foreign "python:math"`, `foreign "node:crypto"` |
| **Tissu mémoire canonique zéro-copie** (TMAD, layout compatible Arrow) | échange de données et tenseurs en mémoire partagée — IPC, `mmap`, pointeurs bruts — sans sérialisation ni copie | **livré** — `shm_*` segments typés + `shm_tptr` ptr brut vers `foreign` C |
| **WebAssembly / Component Model** | Rust, C/C++, Go, C#, Kotlin, AssemblyScript… en mode sandboxé et portable | **livré** — hôte maison MVP+post-MVP+exceptions, composants `with`/instances/canon |
| **VMs & runtimes managés** | JNI/FFM → JVM (Java, Kotlin, Scala, Clojure) ; C-API/embeddings (Python) ; V8 (JS/TS) ; .NET (C#/F#) ; BEAM (Erlang/Elixir) ; Lua, Ruby, PHP, R, Julia | **livré** — `java:`/`dotnet:`/ruby/php + workers Python/Node |
| **GPU & matériel** | Vulkan compute (SPIR-V assemblé, f64/i32/f32) + CUDA (PTX sm_30, CC≥3.0) + Metal (MSL via `objc_msgSend`, macOS) + OpenCL (tout pilote — vérifié GeForce 210) | **livré** — `n_*` routés GPU si `gpu_probe()`, staging device-local + async/fences, fallback CPU auto-validé |

Une **seule surface syntaxique** : `foreign "lang:mod": f(x) -> ty`.
La complexité du runtime reste sous le capot.

## Ce qui est livré et mesuré aujourd'hui

Perf mesurée (i7-870, release) : fib(27) VM **~200 ms** ;
fib(25)×20 VM séq. ~1.65 s → **cristal eval 21 ms (≈×78)** ;
tenseur 100k `n_mul`+`n_sum` ×20 : **132 ms**, pic RSS 13.1 Mio.

- **M1** — langage complet + interpréteur + parallélisme causal auto
- **M2** — modules, méthodes, pool de threads, persistance JUVG2
- **M3** — réécriture de graphe (pliage constant, code mort) + e-classes
- **M4** — traces d'exécution + cristallisation (`--crystal`)
- **E2** — codegen C : scalaires int/float/bool/str (`char*`, `strcmp`,
  `juv_ulen` chars Unicode) + `list<int|float|bool|str>` (lecture,
  mutation `xs[i]=v`, `push` avec retry, `for`, `len` natifs),
  **retours de listes et str**, arité illimitée (`f(int64_t* a)` >8)
- **E2 suite — VM bytecode** (`juv run` par défaut) : fns + corps de
  module compilés en instructions (superinstructions `CmpJ`/`SBinKSt`,
  `TCall` terminal mutuel, `IterRange` paresseux, inline cache `LoadG`,
  cache compilé lock-free), repli `Interp` granulaire par stmt —
  `def` racine → `Func` direct (~0.6 s sur fib(25)×8 ≈ cristal C)
- **C9** — déopt douce : signature inconnue → interpréteur + re-trace
- **C6** — TCO : récursion terminale sans pile
- **M6** — contrats `requires:`/`ensures:` + `state:` persistant par fn
  (par instance de closure) ; erreurs = arêtes causales du graphe
- **M7 v1** — FFI C `foreign` + workers Python/Node persistants +
  **objets distants** (`h.m(a)`, `h[k]`, `h[k]=v`, `h.attr`, `h(args)`
  via `__call__`, kwargs distants)
- **M5** — TMAD v0 : buffers auto-descriptifs `TMAD1` + lecteurs
  C/Python de référence ; **zéro-copie mémoire via codegen** :
  `shm_tptr`/`shm_tinfo` exposent le pointeur brut du segment —
  `foreign` C indexe en place, aucune copie
- **M8** — bignum exact (`big_*`, `bigf_*`) + tenseurs `n_tensor`,
  `n_add`/`n_mul`/`n_dot`, `n_shape`/`n_get`/`n_set`
- **T1** — mémoire partagée nommée zéro-copie `shm_init/put/get`
  (segment inter-processus, layout TMAD) + blocs typés
  `shm_put_t/get_t` + `shm_sweep` pids morts
- **T2** — `foreign "wasm:mod.wasm"` — host Wasm maison zéro-dep :
  MVP + post-MVP + exceptions + **Component Model** (`with`,
  instances imbriquées, canon lift/lower ABI)
- **T3** — ponts managés génériques `langworker`/`langbridge`
  (`foreign "php:f"` — patron process lignes-JSON + objets distants)
  + JVM `java:` + .NET
- **I-4** — `capable(cap, arité)` : appels par capacité déclarative
- **I-6** — preuves `PRF` accumulées dans `.gspdb`, seuil de chaleur
  du JIT (`HOT=8`)
- **I-7** — `juv germe` : binaire auto-adaptatif (GSP + coûts + preuves
  écloses par-CPU à l'installation)
- **T4** — GPU compute **4 backends** : Vulkan (SPIR-V assemblé
  f64/i32/f32, staging device-local, async/fences `n_*_async`),
  **CUDA** (pilote API via dlopen, PTX assemblé `.target sm_30`,
  exige CC ≥ 3.0 — sm_1x hors JIT depuis les pilotes 356+),
  **Metal** (`mtl*.rs` — dlopen `Metal.framework` + `libobjc`
  `objc_msgSend`, sources **MSL** compilées par le pilote,
  buffers `Shared` zéro-copie mémoire unifiée ; abstention
  propre hors macOS), **OpenCL** (DLL vendeur, compilateur
  pilote — **vérifié sur GeForce 210 réelle**, f32/i32) ;
  `n_*` routés Vulkan→CUDA→Metal→OpenCL quand `gpu_probe()`,
  forçage manuel `JUV_GPU=vulkan|cuda|metal|opencl|off` (liste
  à virgules admise), fallback CPU **auto-validé** (le GPU ne
  peut pas renvoyer un résultat faux)
- **F6** — grammaire TextMate + **icône** `.juv` + thème
  `editors/vscode/` ; **H6** — site + `GOVERNANCE.md` +
  `docs/api/builtins.md` + workflow Pages ; **Juv-870** —
  `juv metrics` (consommation i7-870, mesures JOURNAL)
- **DX — tâches masquées** *(livrées)* : une tâche verbeuse en
  Python = un builtin — fs/path (`basename`/`join_path`/`mkdir`/
  `cp`/`mv`/`ls` glob) + `csv_read`/`csv_write`, flux
  `pmap`/`pfilter` (pool, ordre préservé) + `retry`/`timeout`
  (deadline réelle : `sleep` interrompu, `run_cmd` **tué**) +
  `memoize`, `run_cmd`/`sh`/`date`/`read_stdin`, `http_get`/
  `http_post` (`wininet`/`libcurl` dlopen — vérifié réseau réel)
- **M9** *(livré)* — `juv build <cible>` : manifeste `app {}`
  littéral (sandbox) → scan multi-langages + générateurs
  `AndroidManifest.xml`/`Info.plist` → **exe auto-extractible**
  vérifié (payload en queue relu au démarrage) ; android/ios →
  projet généré + abstention nommée sans SDK/Xcode. Runtime :
  `has_permission`/`ask_permission`, `wired_*` série/USB, hook
  `on_start`. Spec `docs/architecture/04-…`, exemple
  `examples/calc.juv`
- **X1** — `juv ingest` : exécuter du code étranger **sans son
  runtime**, parseurs maison zéro-dep. **Python** : parité stdlib
  totale. **JS** : ~97 % des idiomes (+ regex maison). **Lua, C,
  Rust, Julia, R, Elixir** : fronts v0 — le `.juv` émis passe par
  le même GSP et cristallise en C pareil

Le langage au quotidien : fonctions, `class`+héritage,
`try/except/finally`, `match`, décorateurs, lambdas, fermetures,
compréhensions list/dict/set, slices `l[a:b:c]`, f-strings, kwargs,
`import "f.juv"`, sets, `with`, exceptions typées, `mut`, `expr?`.

## Le pipeline

```
fichier .juv
   │  juv_syntax : lexer (indentation) + parser → AST
   ▼
AST ─ juv_gsp : abaissé dans le Graphe Sémantique Persistant
   │             (hash-consé : deux codes identiques = un nœud)
   ▼
GSP ─ juv_eval : évaluateur causal
   │   ├── branches indépendantes → pool de threads (auto)
   │   ├── juv trace enregistre les types réels (.gspdb)
   │   └── juv_cgen émet du C → cc/gcc/clang → .dll → natif
   ▼
Résultat + graphe persisté (réutilisable la fois d'après)
```

**Déopt douce** (C9) : une fonction compilée qui reçoit un type jamais
vu retombe sur l'interpréteur au lieu de planter — `[déopt]` sur
stderr, et sa trace s'élargit pour la re-cristallisation.

## Architecture (un crate = une responsabilité)

| Crate | Rôle | Fichiers clés |
|---|---|---|
| `juv_syntax` | Lexer indentation + parser → AST | `lexer/`, `parser/` |
| `juv_gsp` | Graphe sémantique hash-consé, e-classes, JUVG2 | `graph.rs`, `egraph.rs`, `persist/` |
| `juv_eval` | Évaluateur causal + VM bytecode + pool + traces + FFI + workers | `eval_*.rs`, `vm*.rs`, `pool.rs`, `worker.rs` |
| `juv_cgen` | Émission C, compilation cc/gcc/clang, chargement .dll, host Vulkan | `emit*.rs`, `native*.rs`, `vk*.rs`, `spv.rs`, `gpu.rs` |
| `juv_rt` | Builtins (print, len, range, I/O, maths…) | `builtins.rs`, `*fns.rs` |
| `juv_cli` | Binaire `juv` : run/graph/lex/test/repl/opt/trace | `cmd.rs`, `repl.rs` |

Chaque crate a son `README.md`. Voir `docs/architecture/` (vision,
GSP, causalité, **interop universelle**) et `TRACKING.md` (avancement
case par case — `[x]` fait, `[ ]` à faire).

## Règles du projet

- **Zéro dépendance externe** — tout est écrit maison (parseur,
  format binaire, ordonnanceur, FFI, workers).
- **≤ ~150 lignes par fichier** — un module qui grossit se scinde.
- Messages d'erreur en **français**. Commits signés `fjjjuv`.
- Tests partout : unitaires par crate, golden e2e, stress ×20.

Licence Apache-2.0.
