# TRACKING — Juv : où on en est

**Lecture** : `- [x]` = fait **et testé** · `- [ ]` = pas encore fait.
Seule la case compte. Le **détail complet** de chaque salve
(mécanismes, mesures, fichiers) vit dans **`JOURNAL.md`**
(journal de session local — non versionné, volontairement hors
du dépôt) ; ce fichier ne garde que les résumés et les ouverts.

Perf mesurée (v0.2.4, 28/12 — best-of-3, i7-870 — détail complet
dans `bench/RESULTS.md`) : **natif cristal** sous Python 3.14 et
Node 22 sur les 5 benchs — fib(25)×8 **21.7ms** (vs 394/79),
calls 2M **3.3ms** (vs 471/34), loop 2M **4.5ms** (vs 674/36),
tenseur 100k×20 **48ms** (vs 474/116), `pmap` 8×fib(25) **34ms**
(vs 2162 py-pool / 551 node-workers), démarrage **~150ms** (vs
~300/~290).
Rust stable-gnu, zéro dépendance externe, Apache-2.0.
Repo : github.com/fjjjuv/juv — commits signés `fjjjuv` uniquement.

## État de session

- **Chantier `fix/troisieme-passe` (issue #21)** — campagne
  d'audit 0.2.3 soldée : corruption silencieuse réparée
  (`global` N34, `%`/divmod N46), `from X import Y` lie les
  noms (N48), chaîne Android complète (manifest
  uses-sdk/INTERNET/cleartext N57/58/64, shm→`memfd_create`
  N59, alignement 16 Ko N63), erreurs f-string au site réel
  (N33), balayage de refus ingest nommés (N35/36/37/44/45/53),
  pont permissions `.juv_perms` réel (N62), batch docs
  N38-56 (EN+FR). `examples/` = **9 projets documentés**
  (nouveau `09-mediabox` — app Android réelle pilotée PC).
- **Issue #15 → LIVRÉE dans v0.2.1** (PR #16 mergée, tag poussé,
  release GitHub + 9 assets publiés, gist `latest.json` à jour,
  issue fermée `status/traite`) : codegen C réparé (cast
  `(int64_t)` sur temp `char*` de `print(str)` ; **toute la
  classe de collision réglée** — les fns utilisateur émettent
  `juvf_*`, plus jamais de clash avec `juv_*`/`juvimpl_*`/
  `juv_module_main` : `def main`/`pint`/`err`/`sin`/`d2i`/
  `module_main` tous compilables), nouveau builtin
  `walk(dir[,pat])` (forme `os.walk`, récursif trié), `juv ingest`
  mappe les `os.*` usuels vers les builtins + warning sur les
  `os.*` non mappés. Tests : emit + features11 + ingest + golden
  17/17 + e2e 35 noms réservés.
- **v0.2.1 COMPLÈTE** : 13/13 assets (macOS .pkg+.tar.gz via
  release-packages, jobs relancés après annulation runners),
  notes EN+résumé FR, README/README_FR bumpés par workflow,
  site juv-site bumpé (5f4317e) + déployé par SSH (creds dans
  un fichier local non versionné — voir note séparée hors
  repo), formule `homebrew-juv`
  0.2.1 poussée (`5c95f30`, 4 sha256 réels). `juv` local 0.2.1.
- **Dernier commit** : **2 bugs VM corrigés + examples en projets** —
  peephole n'absorbe plus jamais une cible de saut (`Jmp` du
  ternaire tombait sur `SBin2St` → branche then exécutait le
  else : `1+2+3+4` → `-8` ; fix `vmp.rs` + test régression) ;
  `for` imbriqué ne tue plus l'itérateur externe (`Next` vs
  `PopIter` double-pop). `examples/` = 8 projets documentés
  EN+FR ; `tmp_*` → `bench/` ; `site/` purgé.
- **Avant** : **vrais artefacts multi-OS** —
  `juv build android` produit un **`.apk` signé réel**
  (javac→d8→aapt→zipalign→apksigner, v1+v2+v3 vérifié par
  `apksigner verify`; `libjuv.so` aarch64 via NDK clang.exe) ;
  `juv build linux` → **ELF musl réel x86_64+aarch64**
  (self-contained rustup, zéro toolchain externe) ; `juv build ios`
  → `.ipa` conteneur `Payload/` réel (non signé). SDK Android +
  NDK auto-installés dans `~/.juvsdk` via `jsdk`/`jsdki`.
- **En cours** : rien de bloquant — `.ipa` signé = workflow GitHub
  `macos-14` généré par `juv build ios` (Xcode+codesign sur runner
  gratuit → artifact `ipa-signe`) ; `bipa::signed_ipa` fait le même
  pipeline sur tout Mac local (xcrun clang → codesign ad-hoc → zip).
- **Prochaine étape** : feuille de route langage ci-dessous —
  commencer par **D1 diagnostics** (prérequis à `juv lsp`).
  En parallèle : tester l'`.apk` sur appareil, lancer le workflow
  `juv-ios` une fois pour valider bout-en-bout.

## En un coup d'œil (tout livré)

- [x] **M1** langage complet + interpréteur + parallélisme auto
- [x] **M2** modules, méthodes, pool threads, persistance JUVG2
- [x] **M3** réécriture de graphe + e-classes · **M4** traces + cristal
- [x] **C6** TCO · **C8** seuil `HOT` + `@static` · **C9** déopt douce
- [x] **E2** codegen C (scalaires→listes→dicts/sets→structs→retours,
  ×150) ; **VM bytecode** = moteur par défaut de `juv run`
- [x] **B8** `foreign` C : bloc multi-décl, callbacks Juv→C, structs
- [x] **M5** TMAD v0 + **zéro-copie codegen** (`shm_tptr`/`shm_tinfo`
  → ptr brut du segment vers `foreign` C) · **M6** contrats +
  `state:` + erreurs causales
- [x] **M7** ponts Python/Node : workers persistants + objets distants
- [x] **M8** bignum exact + tenseurs · **T4** GPU compute
  (Vulkan + CUDA + Metal + **OpenCL vérifié hardware**)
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
- [x] **F6** grammaire TextMate + **identité visuelle** (icône
  `editors/vscode/icons/juv-icon.svg` via `languages[].icon` —
  aucun thème d'icônes imposé) · **H6** site + gouvernance ·
  **Juv-870** `juv metrics` par phase

## À FAIRE — le vrai reste

Ordre logique de la feuille de route langage : diagnostics → LSP
(le second nourrit le premier) → sémantique → moteur. Chaque
palier = une release + une vidéo. Issues #2–#10, milestone
« Language roadmap ».

- [x] **D1 Diagnostics filaire** (#2, PR #11) — `fichier:ligne:col`
  + extrait source + caret + « did you mean » (Damerau-Levenshtein,
  transposition=1) dans les DEUX moteurs (VM `Compiled.locs` +
  interpréteur via `patch_loc`). Bilingue FR/EN via `terr!`/`juv
  lang`. Table `Graph.files` → erreur dans un import nomme le bon
  fichier. Livré : `Loc{file,line,col}` sur chaque nœud,
  `intern_stmt` (stmts non-dedup), `suggest.rs`, `diag.rs` rendu.
  Bonus : régression perf VM du dispatch D1 trouvée et corrigée
  (match direct + `locs` paresseux — parité master) ; stress
  `stress3` 8/8 + e2e binaire `diag_e2e` 6/6 ; Danger clean
  (tous fichiers ≤149). Reste : merge PR → release v0.1.7.
  Feuille de route perf « 4 leviers » consignée en commentaire
  #2 (crystal ABI pointeurs, auto-crystal, micro-opts VM,
  par/GPU/AOT).
- [~] **Perf — leviers A+B** (`feat/perf-levers`, stackée sur
  `feat/d1-diagnostics`, PR séparée, réf. #2). Livré :
  **A** — littéral dict en position expression (`dlit`),
  `str`/`int`/`float` en callsites, helpers C `juv_salloc`/
  `juv_i2s`/`juv_dput`/`juv_dputS` + concat `juv_scat`
  arena-persistante → `churn` (dict+str top-level) compile
  100% C via `juv_main` (~300-450ms natif vs ~1300ms
  interprété — bat Node ~250-1000 et Python ~550-1800).
  **B** — auto-crystal sans `.gspdb` : `LEARNED` (sigs vues
  ce run, `learn_call` VM/`learn_sig` enveloppe) fusionné à
  `crystal_map` au codegen ; `adopt_all` → `CRYSTAL` post-
  compile (dispatch natif + deopt gate) ; `DEAD` borne le coût
  (poly vues, sigs non-parsables, refus `emit_fn`) ; armé par
  défaut, `--no-crystal`/`JUV_CRYSTAL_AUTO=0` coupe.
  Bench : fib(28) ~207-224ms auto vs ~550-900ms interprété ;
  taxe ≈ 0 mesurée (dict-fn non-compilable, churn 0-appel).
  **Fix segfault** — `t = t + s` en boucle native allouait un
  buffer `juv_scat` par concat (arena/malloc, jamais libéré :
  200k iters ≈ 20 Go → OOM → NULL deref). String builders :
  var `CStr` non-aliasée → buffer malloc `[cap|len|data]`,
  `juv_srst`/`juv_sapp` (append in-place ×2, self-append
  `t=t+t` via offset) ; analyse d'échappement `emit_esc`
  (`u=t`/store dict/return/call non-builtin → chemin scat,
  immutabilité préservée) ; NULL-checks `salloc`/`nalloc` →
  `juv_err=7` (« out of memory », plus de crash) mappé dans
  `run.rs` + `frame/native`. Tests `cgen4` 5/5.
  Reste : C (micro-opts VM), D (par/GPU/AOT), `__main` à chaud
  pour top-level.
- [ ] **`juv lsp`** (#3) — serveur de langage embarqué (stdio JSON-RPC,
  protocole standard → tous les IDE) ; l'extension `juv ide`
  devient client léger. Palier 1 : sync documents + diagnostics
  en direct. Palier 2 : complétion (builtins, mots-clés, noms du
  fichier + imports via `imports_resolve`), survol docs, signature
  `f(`, go-to-def. Palier 3 : suggestions **depuis `.gspdb`** —
  signatures apprises → « jamais vu un str ici en 40 runs »,
  unique à Juv. Prérequis : parser endurci à la reprise d'erreur
  (code tapé à moitié).
- [ ] **Types appris — revisit décision B** (#4) (« annotations lues non
  vérifiées ») : `: T`/`-> T` optionnels sur `def` (forme déjà dans
  `foreign`) + `juv check` croisant annotations × signatures
  `.gspdb` → erreurs avant exécution + signatures monomorphes
  stables offertes au cristal.
- [ ] **Indépendance prouvée** (#5) — classification pur/impur par
  expression, détection de course en mode check (`--check` /
  `JUV_RACE=1`), promesse documentée : « même programme ⇒ même
  résultat, ou Juv explique pourquoi ».
- [ ] **`async`/`await`/`gather` généralisés** (#6) — étendre le
  mécanisme `n_*_async`/`n_await` (aujourd'hui réservé aux
  tenseurs) à toute fonction ; unifie parallélisme implicite +
  `pmap` + async en UN modèle ; `timeout` s'applique aux awaits.
- [ ] **`enum` + match statique** (#7) — variantes avec/sans charge
  (`Ok(v)`, `Err(c)`) + exhaustivité vérifiée à la compilation
  (le runtime signale déjà « non-exhaustive » *après* le fait).
- [ ] **Protocoles opérateurs** (#8) — étendre le dispatch dunder
  existant (`enter`/`exit`/`str`/`__call__` vérifiés dans
  `eval_stmt.rs`) à `add`/`sub`/`len`/`get`/`iter`/`next`/`eq`/`lt`
  : les classes utilisateur marchent avec `+`, `len()`, `print`,
  `for`, `sorted`.
- [ ] **Cristal v2** (#9) — spécialisation monomorphe gardée +
  inlining spéculatif sur signatures apprises stables, déopt
  (mécanisme C9 existant) : « le programme accélère à chaque run ».
- [ ] **Extension IDE — packaging** (#10) : README embarqué, icône
  marché, description/catégories/`package.json` complet —
  aujourd'hui ni doc ni visuel.

### Résidus SDK-plateforme (bloqués par l'environnement, pas le code)
- `juv dev` hot-reload → exige `adb` (platform-tools — sdkmanager
  peut l'installer dans `~/.juvsdk`).
- **Résolus** : `.apk` réel signé v1+v2+v3 (`apksigner verify`) ;
  `.xapk` réel (manifest.json + apk via `zipw`) ; ELF Linux
  x86_64+aarch64 (musl self-contained) ; `.ipa` signé = pipeline
  `bipa` (xcrun clang → codesign ad-hoc → zip) actif sur macOS
  + workflow `juv-ios.yml` généré (runner `macos-14` gratuit →
  artifact). SDK Android + NDK auto-installés sous `~/.juvsdk`.
  Seule étape externe restante : identité Apple réelle (cert .p12
  via secrets) pour distribution hors sideload.
- **i18n — sources & messages EN (v0.1.5)** : tous les commentaires
  de code (~519 fichiers, 8 crates), erreurs runtime et docs en
  anglais. Macro `juv_rt::terr!(en, fr)` → EN par défaut, FR via
  `JUV_LANG`/`juv lang fr`/config. Docs canoniques EN + miroirs
  `*_FR.md`. Noms d'API publics (`stockage`, `camera`…) inchangés.
  Tests : assertions EN, workspace vert, golden 17/17.
- **Distribution v0.1.5 — release i18n** : `Juv-Setup-0.1.5.exe`,
  `juv.exe`, Linux musl x86_64/aarch64 (tar.gz/run/deb), `install.sh`,
  macOS via CI tag — 9 assets, gist `latest.json` → 0.1.5.
  Fix découvert au build : `httpc.rs` (cfg unix) `terr!` String vs
  `&'static str` OnceLock + strings cfg-gated oubliées.
- **Distribution v0.1.4 — installateurs tous OS livrés** :
  `Juv-Setup-0.1.4.exe` (tâches cochées par défaut forcées, exemples
  récursifs) + `juv.exe` nu ; Linux `tar.gz`/`run`/`.deb` x86_64 +
  aarch64 (ELF musl statiques) ; `install.sh` ; macOS via
  `juv-release.yml`. Gist `latest.json` → 0.1.4. Release : 9 assets.
- **Distribution v0.1.3 — installateurs tous OS livrés** :
  `Juv-Setup-0.1.3.exe` (Inno GUI : licence, PATH coché, `juv ide`,
  assoc `.juv` optionnelle, désinstall propre) + `juv.exe` nu ;
  Linux `tar.gz` x86_64/aarch64 (ELF musl statiques) + vrais
  `.deb` amd64/arm64 (`installer/mk_deb.sh`, ar+tar sous Windows) ;
  `install.sh` POSIX universel (rustup-style) ; macOS
  `.pkg` universal + `tar.gz` via `juv-release.yml` (macos-14).
  **Convention macOS : noms SANS version** — `Juv.pkg` +
  `juv-macos-universal.tar.gz` — pour que les liens
  `releases/latest/download/` des README/WIKI restent valides à
  chaque release sans retouche (les autres assets gardent le
  numéro de version).
  **Checklist release = `sh installer/release.sh`** (bump
  Cargo.toml d'abord) : builds → packaging → tag → release →
  9 assets → gist `latest.json` → réinstall — tout automatisé.
  Contrat complet : [RELEASING_FR.md](RELEASING_FR.md).
  MAJ : `juv update`/`upgrade` via gist public + flag 24 h partagé
  avec l'extension IDE (`extension.js` notifie + `update --apply`).

### Écarts acceptés (documentés, pas des bugs)
- `typeof null` JS → `"undefined"` (`none` couvre null+undefined)
- `delete a[i]` → trou `none`, longueur conservée (choix JS v10)
- `+` JS sur dict/objet → `[object Object]` (jadd, concat str)

### Continu — jalons livrés (les règles restent permanentes)
- [x] Docs/README + TRACKING à jour à chaque salve (GOVERNANCE)
- [x] Juv-870 : mesures publiées (JOURNAL — fib/tenseur, phases)
- [x] H6 : site à jour + `docs/api/builtins.md` + workflow Pages
  (Settings → Pages = un clic pour publier `site/`)
- [x] M5 : zéro-copie mémoire via codegen — `shm_tptr`/`shm_tinfo`
  (ptr brut du segment TMAD → `foreign` indexe sans copie)

## FAIT — résumé par jalon

- [x] **DX** : tâches répétitives masquées — fs/path
  (`basename`/`dirname`/`extname`/`join_path`/`mkdir`/`rm`/`cp`/
  `mv`/`ls` glob `*`/`is_dir` + `csv_read`/`csv_write` maison) ·
  flux (`pmap`/`pfilter` sur pool M2 **ordre préservé** +
  `retry`/`timeout`/`memoize` — deadline coopérative : appels,
  boucles interpréteur ET back-edges VM ; `sleep`/`run_cmd`
  sondent → `run_cmd` **tué** ; `memoize` = `ClosureBody::Memo`
  + cache dict) · système (`run_cmd`/`sh` → `{out,err,code}`,
  `date`/`fmt_time` ISO UTC civil maison, `read_stdin`) ·
  `http_get`/`http_post` → `{code,body}` via `rdl`
  (`wininet.dll`/`libcurl` dlopen — **vérifié réseau réel** :
  example.com 200 + httpbin POST 200)
- [x] **M9** : `juv build` — manifeste `app {}` littéral
  (parseur `blex` sandbox, zéro code exécuté) → scan projet
  multi-langages + garde-fou collisions → générateurs
  `AndroidManifest.xml`/`Info.plist` (tables permissions
  complètes + wired USB) → **exe auto-extractible** vérifié :
  payload `JUVAPP1` en queue → `main` extrait et lance
  l'app (test e2e vert) · `juv build android` → projet
  gradle COMPLET (`JuvActivity.java` généré :
  `requestPermissions` du manifeste, lifecycle → hooks Juv,
  USB OTG `UsbManager`) ; `ios` → `.app` + `Info.plist` +
  `AppDelegate.swift` ; cibles étrangères/SDK absents →
  abstention nommée propre ·
  **M9.3 runtime** : `has_permission`/`ask_permission`
  (routeur desktop honnête) + `wired_open/read/write/close`
  (série/USB via fichiers OS) + hook `on_start` émis par le
  lanceur + `juv dev` (adb probé) ·
  **pont natif `libjuv`** : `juv_eval::AppSession` (thread dédié,
  corps exécuté puis pompe à hooks `on_pause`/`on_resume`/`on_usb`
  → fns Juv, vérifié e2e) + crate `juv_ffi` (cdylib/staticlib :
  API C `juv_app_start/hook/stop` + JNI `com.juv.runtime.JuvBridge`
  zéro-dep — vtable JNIEnv directe) + `JuvBridge.java` fixe et
  extraction d'assets générés · `ios` → `AppDelegate.swift` →
  `juv_app_*` + `juvapp.h` bridging ·
  **Android zero-config (#24)** : pont fichier `.juv_bridge_req/`
  `resp` générique (`abridge` juv_rt ↔ watcher Java généré) —
  `ask_permission` → vrai dialogue `requestPermissions` mid-app
  (N63), `http_get/post` → `HttpURLConnection` (HTTPS/certs
  plateforme, N60), `ui = "web"` → WebView + console `print()`
  (`.juv_bridge_out`, N61) ; scan AST du build → perms/wired
  réellement utilisés fusionnés dans `AndroidManifest.xml` ;
  `.so` STOCKÉ page-aligné via `zipw2::add_stored` (`aapt add -0`
  ignoré — déflate toujours) ; `ui = "web"` sert le bundle
  (index.html/css/js/assets) via `JuvWebClient` généré
  (`https://appassets.juv/` — `file://` refusé API30+) ;
  keystore debug persistant `~/.juvsdk/` + stamp
  `lastUpdateTime` → vraies mises à jour ; **vérifié sur
  appareil réel** (Android 17) : dialogue perm mid-app, http 200,
  `print()` → UI graphique en direct
- [x] **T2** : Component Model complet — modules core embarqués,
  instanciation **avec `with`** (liens fn/global inter-instances
  via pool `wlink`), alias tous sorts, **instances composant**
  (sec 5 → `Nested` + `with` → `provided` récursif), **canon
  lift/lower** : functypes sec 7, opts memory/realloc/post-return,
  ABI scalaires + string (ptr+len utf8, retptr si >1 résultat).
  Hors scope honnête : canon resource.* (noté), types
  component/instance (Err explicite)
- [x] **T4** : Vulkan complet — SPIR-V `n_add`/`n_mul`/`n_dot`/
  `n_sum` f64 + réduction multi-pass + dtype i32 + **staging
  device-local** (`vks` — staging HOST + copies `cmd_copy` +
  barrières, auto-choisi si `has_dl`) + **async/fences**
  (`vka::Job` — submit non-bloquant, `n_add_async`/`n_mul_async`/
  `n_await` jetons ; CPU = jeton résultat prêt) + **f32 opt-in**
  (`spv4`/`vkf`/`vkn::run_red_f32` + `n_add32`/`n_mul32`/`n_sum32`
  — palier CPU arrondi f32→f64 = parité bits). Tout auto-validé
  au 1er dispatch (`*_TEST` atomic) ; **+ CUDA** (pilote API
  `cu*.rs`/`cuptx` — PTX assemblé `.target sm_30`, exige CC≥3.0 :
  la GeForce 210=1.2 s'abstient proprement, sm_1x a perdu son
  JIT depuis les pilotes 356+ — sondé, matrice ISA = 209) **+
  OpenCL** (`cl*.rs`/`clsrc` — DLL vendeur DriverStore,
  compilateur pilote : **vérifié sur vrai hardware** — GeForce
  210 f32 : `n_add32`/`n_mul32`/`n_sum32`/`jv_dot`/`jv_sum` +
  i32, 500 launches stables RSS 42,9 Mio) **+ Metal**
  (`mtl*.rs`/`mtlsrc` — dlopen `Metal.framework` + `libobjc`
  `objc_msgSend` transmuté par signature, sources **MSL**
  compilées par le pilote `newLibraryWithSource:`, buffers
  `Shared` + `[contents]` zéro-copie mémoire unifiée, pipelines
  cachés, autoreleasepool ; hors macOS → abstention propre,
  sur Mac réel → auto-validation CPU au 1er dispatch — jamais
  de mauvais résultat). **Bug corrigé** : `juv run` ne posait
  jamais les hooks GPU → tout GPU était fallback CPU silencieux.
  **Forçage manuel** : `JUV_GPU=vulkan|cuda|metal|opencl|off`
  (`gpupick` — liste à virgules admise, valeur inconnue → warning
  + auto ; `probe`/`device_name` y vivent)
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
  dtype+dims row-major) + **sweep** refs des pids morts (registre
  @24 — >5 attachés simultanés = non suivis, limite doc) ;
  **M5 zéro-copie** `shm_tptr`/`shm_tinfo` (ptr brut → `foreign`)
- [x] **T2** : host maison (MVP + tail-call/sign-ext/trunc_sat/
  exceptions/multi-mémoire/bulk/tables), `wasm_read/write/setg/imp`,
  fallback worker Node ; **Component Model** (`wasm/comp*` +
  `wlink`) : conteneur `0x0d 0x00 0x01 0x00`, modules core
  embarqués via `bin::parse`, `with` (liens fn/global entre
  instances — pool `WPOOL`, `call.rs` route les imports),
  alias tous sorts + instances composant imbriquées, canon
  lift/lower ABI scalaires+strings, `export (func)` → `call_func`
- [x] **T3** : `langworker` générique → ruby/php ; JVM `java:` ; .NET
- [x] **T4** : SPIR-V assemblé `n_add`/`n_mul`/`n_dot` f64,
  auto-validation CPU au 1er dispatch, fallback transparent ;
  **réduction multi-pass** `n_sum` (arbre ping-pong `spv3`/`vkn`)
  + **dtype i32** (`shader_i`/`vki32`, tenseurs `Int`<2³¹) ;
  **staging device-local** (`vks`+copies+barrières), **async/fences**
  (`vka::Job`+jetons `n_*_async`/`n_await`), **f32 opt-in**
  (`n_add32`/`n_mul32`/`n_sum32`, palier CPU = parité bits)
- [x] **E2 fix** — **retour implicite cristallisable** : `ExprStmt`
  terminal ≡ `return` (`emit_tail`, propagation `If`/`Seq`) ;
  l'idiome `def f(n): n*n` partait silencieusement en interprété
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
- [x] **Juv-870** : wall/cpu/RSS + phases load/cgen/eval —
  mesures publiées JOURNAL (fib VM/cristal, tenseur 100k)
- [x] **H6** : site `site/` à jour + `docs/api/builtins.md` +
  workflow `.github/workflows/pages.yml` (déploiement = activer
  Pages dans Settings)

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
