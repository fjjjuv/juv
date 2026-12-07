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

- **Dernier commit** : `858fb86` — JS v11 (switch fallthrough exact,
  `let f = function`/`let C = class`). 50 commits au total.
- **En cours** : JS v12 — `static`/`get`/`set` de classe. Parse fait
  (`jsp2.rs`, non commité) ; reste `jset` eval-side + dispatch
  getters/setters dans `js_prop`, puis suite + commit.
- **Prochaine étape** : finir v12, puis descendre la liste « À faire »
  (regex JS = plus gros morceau restant).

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
  maison) ; **JS** v1→v11 (~90% idiomes, corpus node-vs-juv vert)
- [x] **F6** grammaire TextMate · **H6** site + gouvernance ·
  **Juv-870** `juv metrics` par phase

## À FAIRE — le vrai reste

### En cours
- [ ] **JS v12** `static`/`get`/`set` — voir État de session

### Front-ends (X1)
- [ ] JS : **regex `/…/`** — moteur regex maison (NFA) zéro-dep,
  plus gros morceau restant
- [ ] JS : labels (`l:`/`break l`), bloc `static {}`, `o.m: function`
  membre d'objet, IIFE `function`/`class` hors `let`, itérateur
  `.next()` (générateurs Juv eager), ré-export nommé de `export *`
- [ ] X1 : front-end **Lua** ; front-ends C/Rust (non commencés)

### Interop & runtime
- [ ] **T1** : layout Arrow/TMAD complet dans shm ; refcount haut si
  process tué sans `shm_close` (limite connue)
- [ ] **T2** : Component Model
- [ ] **T3** : BEAM, R, Julia (JSON stdlib absent → parseur maison)
- [ ] **T4** : réductions multi-pass/tuiles, staging, async ;
  Metal/CUDA = **bloqué zéro-dep** (pas de Rust-objc/CUDA sans crate) ;
  f32/int
- [ ] **VM** : registres typés (Int/Float en slots, sans enum `Value`)
- [ ] **M8** : IR polyèdres (fondation GPU/T4)
- [ ] **I-2** : exploration d'équivalences en tâche de fond

### Écarts acceptés (documentés, pas des bugs)
- `typeof null` JS → `"undefined"` (`none` couvre null+undefined)
- `continue` dans un case de switch frappe le `for` interne
- `delete a[i]` → trou `none`, longueur conservée (choix JS v10)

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
  top-level compilé, flatten call −38%, chemins num −25%, for-slot
- [x] **Lazy `range`** dans `for` : −94% RSS
- [x] **I-4** : argmin coût réel + fenêtre `Cw` + poids localité +
  `CPC` persisté + re-sonde 1/64
- [x] **I-6** : `PRF`/`ERR`/`PRW` persistés, `juv test` = trace,
  exploités par l'extraction I-2 (`escore`)
- [x] **I-7** : JUVGERM par CPU ; watcher + `HOTPEND` → recristal
- [x] **T1** : `shm_init/put/get/getlist/close/refs/free` + `juvshm` Py
- [x] **T2** : host maison (MVP + tail-call/sign-ext/trunc_sat/
  exceptions/multi-mémoire/bulk/tables), `wasm_read/write/setg/imp`,
  fallback worker Node
- [x] **T3** : `langworker` générique → ruby/php ; JVM `java:` ; .NET
- [x] **T4** : SPIR-V assemblé `n_add`/`n_mul`/`n_dot` f64,
  auto-validation CPU au 1er dispatch, fallback transparent
- [x] **X1 Python** : `python -c ast` → Json → .juv puis parseur
  maison (parité stdlib 3.14 top-level, succès et refus)
- [x] **X1 JS v1→v11** : lexer/Pratt/stmts → Json pyast partagé ;
  functions/classes/for/switch+fallthrough/try/flèches/destructuring/
  spread/`?.`/`??`/bitwise/gabarits/import-export/`arguments`/virgule/
  `1_000`/`o.k` agnostique (`jget`/`jdel`/`jtype`) ; builtins
  `jstype`/`jnum`/`jparse`/`jstr`/`jmath`/`jpint`/`jradix`/`jfixed`/
  `jseq`/`jrest`/`jrep1` + mutations `jsmut` ; 7 fichiers de tests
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
