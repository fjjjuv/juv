# TRACKING — Juv : où on en est

**Lecture** : `- [x]` = fait **et testé** · `- [ ]` = pas encore fait.
Seule la case compte. Le **détail complet** de chaque salve
(mécanismes, mesures, fichiers) vit dans **`JOURNAL.md`** — ce
fichier ne garde que les résumés et la liste des ouverts.

Perf mesurée (i7-870) : fib(27) interprété 2.35s → parallèle **0.82s
(×2.9)** ; fib(25)×20 : 103s interprété → **0.69s compilé C (≈×150)**.
Rust stable-gnu, zéro dépendance externe, Apache-2.0.
Repo : github.com/fjjjuv/juv — commits signés `fjjjuv` uniquement.

## État de session

- **Dernier commit** : **T2 Component Model v0** (`wasm/comp*` —
  conteneur, instanciation feuille, exports `core func`→host
  maison) (**70 commits**).
- **En cours** : — (le « À FAIRE » est vidé : reste le résidu
  T4 documenté, non vérifiable sans device GPU).
- **Prochaine étape** : résidus T4 (staging/async/f32 dès qu'un
  device Vulkan est dispo pour auto-valider) ; Metal/CUDA restent
  bloqués par la règle zéro-dep.

## En un coup d'œil (tout livré)

- [x] **M1** langage complet + interpréteur + parallélisme auto
- [x] **M2** modules, méthodes, pool threads, persistance JUVG2
- [x] **M3** réécriture de graphe + e-classes · **M4** traces + cristal
- [x] **C6** TCO · **C8** seuil `HOT` + `@static` · **C9** déopt douce
- [x] **E2** codegen C (scalaires→listes→dicts/sets→structs→retours,
  ×150) ; **VM bytecode** = moteur par défaut de `juv run`
- [x] **B8** `foreign` C : bloc multi-décl, callbacks Juv→C, structs
- [x] **M5** TMAD v0 · **M6** contrats + `state:` + erreurs causales
- [x] **M7** ponts Python/Node : workers persistants + objets distants
- [x] **M8** bignum exact + tenseurs · **T4** Vulkan compute GPU
- [x] **T1** shm zéro-copie inter-processus · **T2** host wasm maison
  (MVP + post-MVP + WASI-lite + exceptions) · **T3** ruby/php/java/dotnet
- [x] **I-2** coût appris · **I-4** `capable` coût+localité ·
  **I-6** preuves persistées · **I-7** germe + recristal à chaud
- [x] **X1** `juv ingest` : **Python** parité stdlib totale (parseur
  maison) ; **JS** v1→v18 (~97% idiomes, corpus node-vs-juv vert) ;
  **Lua** v0 (tables, boucles, fonctions) ; **C** v0 (structs,
  `for`→`range`, `switch`, `printf` — corpus vert) ; **Rust**
  v0 (struct/impl→class, `match`, macros, méthodes std→builtins) ;
  **Julia** v0 + **R** v0 + **Elixir** v0 (T3 — patterns, pipes,
  routage stdlib→builtins)
- [x] **F6** grammaire TextMate · **H6** site + gouvernance ·
  **Juv-870** `juv metrics` par phase

## À FAIRE — le vrai reste

### Interop & runtime
- [x] **T1** : layout Arrow/TMAD complet dans shm (`shm_put_t`/
  `shm_get_t`) ; `shm_sweep` réclame les refs des pids morts
  (registre @24 — >5 attachés simultanés = non suivis, limite doc)
- [x] **T2** : Component Model v0 (`wasm/comp*`) — conteneur
  `0x0d 0x00 0x01 0x00` : sections, modules core embarqués via
  `bin::parse`, instanciation feuille (`with` = erreur nette),
  alias/inline-exports résolus, `export (core func)` → `call_st`
  de l'hôte maison. Hors v0 : canon/ABI canonique, `with`,
  instances composant (notes explicites, jamais de faux)
- [x] **T3** : **Julia + R + BEAM(Elixir) v0 faits** (`jlp*`/`rr*`/
  `el*`, parseurs maison — zéro dep)
- [~] **T4** : **réduction multi-pass** `n_sum` (`spv3`/`vkn` —
  arbre ping-pong `o[gx]=a[gx]+a[gx+half]`, tuiles = workgroups
  de 64) + **dtype int** (`spv::shader_i`/`vki32` — tenseurs `Int`
  tenant en i32, sortie reconvertie Float = parité CPU). Reste
  reporté (non vérifiable sans device — `gpu_probe()`=0 ici) :
  staging device-local, async/fences, f32 (perte de précision =
  divergence `type()`/résultat vs CPU) ; Metal/CUDA bloqué zéro-dep
- [x] **VM** : registres typés (Int/Float en slots, sans enum `Value`)
- [x] **M8** : IR polyèdres (fondation GPU/T4) — `juv poly`
- [x] **I-2** : exploration d'équivalences en tâche de fond

### Écarts acceptés (documentés, pas des bugs)
- `typeof null` JS → `"undefined"` (`none` couvre null+undefined)
- `delete a[i]` → trou `none`, longueur conservée (choix JS v10)
- `+` JS sur dict/objet → `[object Object]` (jadd, concat str)

### Continu (règles permanentes — jamais « finis »)
- [ ] Docs/README + TRACKING à jour à chaque salve (GOVERNANCE)
- [ ] Juv-870 : publier les mesures par jalon
- [ ] H6 : déploiement du site, docs API
- [ ] M5 : zéro-copie mémoire via codegen (suite TMAD)

## FAIT — résumé par jalon

- [x] **Codegen C** : int/float/bool/str, `list<T>`×4 mutables,
  `dict<K,V>`/`set<T>`/`struct:Nom` entrée+retour — ABI i64, codes
  `err`, write-back ; sigs monomorphes tracées
- [x] **C8** : `.gspdb` → cristal auto ; `HOT=8`, `JUV_CRYSTAL_HOT`
- [x] **B8** : marshalling int/bool/float/str/list/struct-ptr,
  callbacks 8 slots, deadlock FFI corrigé
- [x] **VM** : pile partagée, `TCall`, superinstructions, inline cache,
  top-level compilé, flatten call −38%, chemins num −25%, for-slot,
  **registres typés** `TSlot` Int/Float en index absolu (−10/15% boucle)
- [x] **Lazy `range`** dans `for` : −94% RSS
- [x] **I-4** : argmin coût réel + fenêtre `Cw` + poids localité +
  `CPC` persisté + re-sonde 1/64
- [x] **I-6** : `PRF`/`ERR`/`PRW` persistés, `juv test` = trace,
  exploités par l'extraction I-2 (`escore`)
- [x] **I-2** : équivalences d'exploration (`not(cmp)`, `a+(-b)`,
  `ifexp` cond niée via `signature` canonique) + worker
  `explore` en tâche de fond dans `juv trace` (persiste `.gspdb`)
- [x] **M8** : IR polyédrique v0 — `juv poly` : boucles `for i
  in range()` → domaines affines, accès `A[i][k]` → dépendances
  avec vecteurs distance `[−1]`, rapports non-affines listés
- [x] **I-7** : JUVGERM par CPU ; watcher + `HOTPEND` → recristal
- [x] **T1** : `shm_init/put/get/getlist/close/refs/free` + `juvshm`
  Py ; **blocs typés Arrow/TMAD** `shm_put_t/get_t` (magic `'TM'` +
  dtype+dims row-major) + **sweep** refs des pids morts
- [x] **T2** : host maison (MVP + tail-call/sign-ext/trunc_sat/
  exceptions/multi-mémoire/bulk/tables), `wasm_read/write/setg/imp`,
  fallback worker Node ; **Component Model v0** (`wasm/comp*`) :
  conteneur + instanciation feuille + exports `core func`
- [x] **T3** : `langworker` générique → ruby/php ; JVM `java:` ; .NET
- [x] **T4** : SPIR-V assemblé `n_add`/`n_mul`/`n_dot` f64,
  auto-validation CPU au 1er dispatch, fallback transparent ;
  **réduction multi-pass** `n_sum` (arbre ping-pong `spv3`/`vkn`)
  + **dtype i32** (`shader_i`/`vki32`, tenseurs `Int`<2³¹)
- [x] **X1 Python** : `python -c ast` → Json → .juv puis parseur
  maison (parité stdlib 3.14 top-level, succès et refus)
- [x] **X1 JS v1→v18** : lexer/Pratt/stmts → Json pyast partagé ;
  functions/classes/for/switch+fallthrough/try/flèches/destructuring/
  spread/`?.`/`??`/bitwise/gabarits/import-export/`arguments`/virgule/
  `1_000`/`o.k` agnostique (`jget`/`jdel`/`jtype`) ; builtins
  `jstype`/`jnum`/`jparse`/`jstr`/`jmath`/`jpint`/`jradix`/`jfixed`/
  `jseq`/`jrest`/`jrep1` + mutations `jsmut` ; `#x` privé +
  `Symbol` (`jsym*`) ; `export *` par nom (module relu) ; **regex maison**
  (`/…/` lexer-disambigué, backtracking, `$1`/`$&`/classes/lazy/
  `^`/`$`/`\b`, `g`/`i`/`m`/`s`) ; 7 fichiers de tests
- [x] **X1 Rust** : `.rs` → `.juv` (struct/impl→class, `match`→
  If/IfExp, macros, méthodes std→builtins `r*`, var→type tracké)
- [x] **X1 Julia/R/Elixir** (T3) : parseurs maison `jlp*`/`rr*`/
  `el*` — Julia (broadcast `.+`, `1:a`, `end`-blocs, `isa`,
  compréhensions), R (`<-`/`->` chaînés, `v[a:b]`→Slice, `%x%`,
  `...`→`*args`, routage stats), Elixir (patterns multi-clauses→
  chaîne If+`when`, `|>` via `call_of`, `case`/`cond`/`for`/`try`/
  `with`→walrus, `&f/N`→Lambda, `defstruct`→class, `defmodule`
  aplati) ; fix assoc. Pratt `rb>lb` partagé
- [x] **Juv-870** : wall/cpu/RSS + phases load/cgen/eval

## Décisions figées (le « pourquoi »)

- [x] **A** — Juv, Apache-2.0, `.juv`, `seq:` (parallèle par défaut) ;
  cible : devs Python qui veulent la perf
- [x] **B** — famille Python, indentation, `mut`, `none`, f-strings,
  annotations lues non vérifiées
- [x] **C** — valeurs par valeur, listes `Arc<Mutex>`, déterminisme
- [x] **D** — GSP = DAG hash-consé + e-classes ; binaire maison
  (SQLite écarté : zéro-dep)
- [x] **E** — interpréteur → codegen C → VM par défaut
- [x] **F** — workspace cargo, parseur maison, tests unitaires +
  golden + stress
- [x] **H** — RAII Rust, `int` i64 wrapping, str chars Unicode

## Surface du langage

POO + héritage + dunder, exceptions typées, `for/while…else`,
params défaut, kwargs/`*args`/`**kw`, décorateurs, `match`
(littéraux/captures/listes/gardes/or/MatchClass kwd), fermetures,
`global`, `with`, `getattr/setattr`, `yield`, `expr?`, sets +
compréhensions, I/O fichiers, slices Python exactes, walrus,
patterns `[a,*rest,z]`, retour implicite, REPL `save`/`load`.
