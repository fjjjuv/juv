# JOURNAL — Juv : détail historique du développement

## `installer/release.sh` — pipeline release en une commande

Le gist `latest.json` (canal `juv update`) était une étape MANUELLE
de la checklist → risque d'oubli à chaque release. Désormais
`sh installer/release.sh [notes.md]` enchaîne TOUT : gardes (tree
propre + HEAD==origin/master) → builds win+musl×2 → Inno →
tar.gz/run/deb → tag+push → release GitHub (créée ou réutilisée) →
9 assets (remplacés si existants — idempotent) → **gist PATCH** →
réinstall locale. Filet CI : job `gist` dans `juv-release.yml`
patch le gist aussi — secret `GIST_TOKEN` créé via API
(sealed box, clé publique du repo ; `GITHUB_TOKEN` ne peut pas
écrire les gists) → même un `git push origin v*` seul couvre
tout. `python` requis sur la machine (parsing JSON API).

## Release v0.1.4 (post-salves VM + examples)

Tag `v0.1.4` → release GitHub créée (9 assets : Setup.exe, juv.exe,
run×2, tar.gz×2, deb×2, install.sh) ; gist `latest.json` → 0.1.4 ;
machine réinstallée (juv 0.1.4 + ext 0.1.4 ×3 IDE) ; CI `release-packages`
déclenchée pour macOS. Fix Inno : `[Files]` sur `examples\*` en
`recursesubdirs` (la réorg en projets avait vidé la racine `*.juv` →
compile abort) + icône « Essayer » → `01-premiers-pas\hello.juv`.

## Salve « 2 bugs VM réels + examples en projets » (post-0.1.3)

### Bug A — peephole : sauts vers une instruction fusionnée (corruption silencieuse)

`vmx.rs` → **`vmp.rs`** : le peephole `SBin*+Store`/`SBin*+JmpIfF`
fusionnait une fenêtre dont la DERNIÈRE instruction était la
cible d'un `Jmp`/`JmpIfF`/`Next`. Cas réel (`mini_calc`) :
`v = v + r if op == "+" else v - r` — le `Jmp` de la branche then
ciblait le `Store` final ; le peephole transformait
`[SBin2(1,4,Sub), Store]` en `SBin2St` à cette position → la
branche then atterrissait sur l'instruction fusionnée et
recalculait `v - r`. `1+2+3+4` rendait `-8` en VM (interp : 10).
Fix : collecte des cibles de saut avant les 2 passes, fenêtre
refusée si une cible tombe dans `k+1..k+w` (le début `k` reste
permis — glisser via `Nop` = exécuter le motif entier).
Régression : `vm_tests.rs` (juv_cli — processus `juv run` isolé ;
un test inline `set_vm(true)` cassait les tests parallèles —
flag global). Debug ajouté : `JUV_VMDUMP=1` dumpe les `ops`
compilés (`vmc.rs`).

### Bug B — `for` imbriqué : itérateur externe tué (vmi2.rs)

`Next` sur `Done` faisait `iters.pop()` ET le `PopIter` en sortie
de boucle re-dépilait → en `for` imbriqué, l'itérateur EXTERNE
mourrait → `itérateur manquant` dès le 2ᵉ passage (`for x in f():
for y in f():` — reproduit `a b` puis crash). Fix : `Next` saute
vers `end` sans dépiler ; `PopIter` (atteint par les chemins
normal et break) fait la dépile unique. Vérifié `a b c d`.

### Examples réorganisés en 8 projets documentés

`examples/` → projets numérotés, chacun avec README EN+FR :
`01-premiers-pas` (5 fichiers déplacés), `02-parallele` (bench
pmap ×2.5 réel), `03-outil-cli` (wordcount — args après `--`),
`04-api-client` (http réel, zen de GitHub), `05-sitegen` (md→html),
`06-data-pipeline` (ETL csv complet), `07-meta-langage`
(mini_calc — lexer+parseur en Juv), `08-app-manifest` (`app {}`
= manifeste `juv build`, PAS exécutable — corrigé).
Purge : `site/` (index.html orphelin) supprimé ; `tmp_*` →
`bench/` renommés proprement (fib/calls/loop/tens/par + refs
py/js/rs + READMEs) ; références mises à jour (ci.yml, AGENTS,
CONTRIBUTING, README×2, index examples).
⚠ Piège documenté : `mut i` dans une fn remonte la chaîne de
scopes (`assign` → nonlocal implicite) — un `i` module est
écrasé par le `mut i` de la fn (wordcount : renommé `rang`).

## Salve « i18n : anglais par défaut + config persistante » (post-0.1.3)

- **`lang.rs`** : défaut passé de FR → **EN** (langue
  internationale). Priorité : `JUV_LANG` > `~/.juv/config`
  (`lang = "fr"`) > `LANG`/`LC_*` > EN.
- **`~/.juv/config`** : fichier utilisateur clé=valeur —
  `config_get`/`config_set` préservent toutes les lignes
  inconnues (prêt pour les futurs réglages cpu/gpu) ; les
  installateurs et updates ne l'écrasent jamais.
- **`juv lang [en|fr]`** : affiche ou persiste la langue —
  le français se choisit depuis la ligne de commande et reste
  mémorisé entre les sessions.
- **Inno** : `[Languages]` english en premier (défaut),
  français toujours proposé à l'installation.
- **Docs** : README/WIKI/INDEX — lien EN canonique en premier ;
  mentions « erreurs en français » corrigées (GOVERNANCE,
  CONTRIBUTING) ; commentaires de code → anglais (règle
  GOVERNANCE), migration progressive.
- **Tests** : `cgen_tests.rs` — helper `crystal_banner[_n]`
  accepte les bannières FR et EN (le process hérite du lang).
- Reste à faire : messages d'erreur du runtime (`juv_eval`/
  `juv_rt` sont en français en dur — le `t()` ne couvre que
  `juv_cli`) et traduction des commentaires FR existants.

## Salve « i18n universelle EN/FR » (post-0.1.3)

- **`crates/juv_cli/src/lang.rs`** : détection `JUV_LANG` →
  `LANG`/`LC_ALL`/`LC_MESSAGES` (`en*`→EN), défaut **français** —
  les messages d'erreur historiques et les golden tests restent
  intacts (`17 passés` FR / `17 passed` EN, tous verts).
- `t("fr", "en")` appliqué aux surfaces visibles : usage complet
  (EN traduit ligne à ligne), `commande inconnue`, bannières
  `[cristal →]`/`[crystal →]`, `erreur:`/`error:`, `[juv: f en/in]`,
  trace (`explore`, `graph+traces`, `not saved`), `juv test`
  (`passés/échoués` → `passed/failed`), `juv ide` (+ `--remove`).
- **Inno** : `installer/juv.iss` bilingue complet — tâches, groupe,
  description [Run], noms des icônes passés en `[CustomMessages]`
  `french.*`/`english.*` (l'assistant choisit déjà sa langue au
  démarrage) + **tâches toujours cochées** (`CurPageChanged`
  force-check : Inno restaurait l'état décoché des installs
  précédentes).
- **Docs** : section « Translations welcome / bienvenues » dans
  CONTRIBUTING{,_FR} — appel explicite à contributions (CLI,
  installeur, docs `_XX`).

## Salve « juvimpl directs + -O3 march=native + arène n_* » (post-0.1.3)

Re-mesure de zéro (machine bruyante, écarts ±50% d'un run à l'autre —
les ordres de grandeur restent stables) : baseline v0.1.3
fib ~21–98ms, calls ~3–14ms, loop ~2–8ms, tens ~30–115ms,
par ~25–75ms ; refs Rust -O fib ~8–11ms, calls ~2–7ms, tens ~9–22ms ;
Node ~34–104ms ; Python ~350–516ms (benchs commités `tmp_*`).

**Trois optimisations livrées** (commit `cc1727b`) :

1. **Garde récursion dans `juvimpl`** (`emit_rec.rs`, 100 ln) :
   le compteur `juv_d` + le check `>5000` migrent du wrapper
   `juv_<n>` vers le corps `juvimpl_<n>` ; les self-calls internes
   sont réécrits en `juvimpl_<n>(` direct (plus de double passe
   wrapper) ; décrément garanti sur TOUT chemin de retour par
   `int64_t __gd __attribute__((cleanup(juv_ddec)))=0;`
   (attribut GNU cleanup — fonctionne aussi via `juvimpl` direct).
   Le wrapper devient `return juvimpl_<n>(cargs);` — une seule
   couche d'appel par récursion.
2. **`-O3 -march=native`** (`build.rs`) : tenté en premier, repli
   `-O2` si le compilateur refuse — la dll est un cache local
   jamais distribué → vectorisation AVX des boucles `n_*` safe.
3. **Arène bump `juv_nalloc`** (`cgen_preamble.rs`) : tampon
   statique 32 Mo + pointeur bump ; `n_tensor/n_mul/n_add/n_scale`
   allouent en ~5ns au lieu d'un `malloc` (repli `malloc` au-delà
   de 32 Mo). `tmp_tens` fait 40 allocations de 800 Ko → arène.

**Gains mesurés (chaud, --time)** : fib eval ~21ms → **13.8ms**
après -O3 (sous Node ~34-43ms, sous Rust -O ~8-11ms — même
magnitude) ; tens 44ms → **30-39ms** (arène). calls ~4.3ms,
loop ~3.4ms inchangés.

**Cold start (premier run = gcc one-shot, cache miss)** mesuré :
fib 1199ms, calls 648ms, loop 683ms, tens 1515ms → tout sous 2s,
absorbé une fois par version de programme (`.cg.sha`).

**Éliminé** (commit `3dcc862`) : `juv trace` pré-chauffe désormais
le cristal — après sauvegarde `.gspdb`/`.juvtraces` il recharge la
carte (`load_crystal`) + les preuves (`set_cs_proofs`) et appelle
`crystal_codegen` → la dll est compilée DANS le trace (message
`[cristal → N fn pré-compilées]`), le `juv run` suivant est chaud
directement (warm.juv : trace → run = **4.7ms**, zéro attente gcc).
Piège corrigé à mi-parcours : `CRYSTAL`/`CSPROOFS` ne sont peuplés
qu'au `load()` du run — pendant `trace` la carte est vide → premier
essai ne compilait rien (silencieux). Recharger les artefacts
fraîchement écrits résout le premier trace autant que les suivants.
Module refusé par le périmètre : pas de gcc payé, pas de message —
propre.

**Batterie QA supplémentaire** : parité interprété/natif OK sur
retours anticipés + mutation (e5), boucle+mod+mutation (e6),
shadowing global/local (e7), division par zéro (e8, rc=1 des deux
côtés), unicode + int64 overflow wrap (`9223372036854775800+7`
→ `...807` identique) ; dll corrompue → erreur FR + repair
(rebuild 41707→42268 octets) ; garde `sumd(6000)` →
`récursion trop profonde (max 5000)` rc=1, stderr propre.

Tests : emit_tests **19/19** (`emits_fib_recursion` mis à jour
sur la nouvelle structure), golden **17/17**, workspace vert.
Note transparence : `emit_tests.rs` fait 298 lignes (déjà 294
avant — violation pré-existante de la règle 150, à scinder plus
tard ; fichiers src/ touchés : 100/109/61 lignes, conformes).

## Salve « promotion Int→Float + Ident-reads » → v0.1.3

Re-mesure honnête du plateau précédent (3 runs à chaud, wall-clock
inclus) : la « régression calls à 15,5 s » du brief était un coût
one-shot de gcc — à chaud `calls` = **2,7–3,6 ms** (Node 139 ms).
Le trou réel restant : `tmp_tens` à **3,1 s**.

**Cause racine** : `mut acc = 0` (Int) puis `acc = acc + n_sum(c)`
(Float) — une variable changeant de type était refusée par
`collect_vars` → module entier interprété → n_* appelés par FFI
élément par élément.

**Fix — promotion Int→Float gardée** (`emit_vars.rs`) : la
réassignation Int→Float est autorisée SI la variable n'a été lue
dans AUCUN statement précédent (sinon `print(acc)` en phase Int
afficherait `0.0` au lieu de `0` — divergence). `Ctx.reads`
(`RefCell<BTreeSet>`) enregistre les lectures : bras `Ident` de
`expr()` + bras `Ident` de `collect_vars` (les lectures hors
`expr()` — args de `print` dans `ExprStmt`, conditions — passent
par `map_children`, jamais par `expr` : trou corrigé après test
m4 qui a débusqué la divergence `0`→`0.0`). Lecture dans sa
propre RHS (`acc = acc + n_sum`) autorisée — numériquement
identique en double. Tout autre cas → refus → interprété → correct.

**Résultat : tens 3100ms → 21–39ms** — sous Node (138ms) ×5,
sous Python (357ms) ×11.

Tests : emit_tests 19/19 (`refuses_type_changing_var` réécrit sur
le cas garde + nouveau `promotes_unread_int_to_float`), golden
17/17, m4 vérifie le refus → interprété (`0`/`1.5` exacts).

**Vérification parallèle** (`parh.juv`, 8×fib(30) natif ~215ms/
tâche) : `--seq` 1730ms vs auto **172ms → speedup ×10**. Le ×1,13
du brief était un artefact : fib natif ≈3ms/tâche, le pool n'a
plus de travail à diviser — le parallélisme est intact.

Tableau final (cette machine, 3 runs à chaud, `--time` interne) :

| bench | Juv natif | VM pure | Python 3.14 | Node 22 |
|---|---|---|---|---|
| fib(25)×8 | **30–36ms** | 545ms | 300ms | 86ms |
| calls 2M | **2.7–3.6ms** | 408ms | 543ms | 139ms |
| loop 2M | **1.7–3.7ms** | 254ms | 334ms | 118ms |
| tens 100k×20 | **21–39ms** | 1.23s | 357ms | 138ms |
| par pmap×8 | **24–27ms** (×10) | 301ms | mp 2612ms | — |

Wall-clock processus complet : juv-fib ~110ms vs node ~200ms —
startup inclus, Juv gagne encore.

## Salve « QA + durcissement natif » → v0.1.2 (session perf, suite)

Batterie de tests hostile sur le nouveau cristal : modification
de script → recompile ; commentaire seul → C identique → dll
réutilisée (mtime inchangé) ; rafale d'éditions ; doubles runs
concurrents sur la même dll (le perdant du lock gcc retombe sur
l'interprété — `ld.exe Permission denied` géré gracieusement) ;
parité interprété vs `--crystal` sur 20+ programmes (classes,
import, f-strings, dict/set, lambdas, match, compréhensions,
générateurs, `pmap`, mixte import+natif).

**Bugs trouvés et corrigés :**

1. **Float `0.1+0.2` natif = `0.3`** au lieu de
   `0.30000000000000004` — boucle `juv_pflt` était `p<17` alors
   que le round-trip `%.*g` peut exiger la 17ᵉ décimale → `p<=17`.
2. **dll corrompue = fallback interprété PERMANENT** — `fresh()`
   voit le sha identique, saute gcc, `dlopen` échoue → `finish_lib`
   (`cgen_fin.rs`, extrait de `cgen.rs` pour la règle ≤150 lignes)
   rebuild une fois si des symboles attendus manquent après un
   chargement « frais ». Pas de boucle : un rebuild qui laisse
   les symboles absents rend `got` simplement.
3. **Récursion native sans limite** — `sumd(6000)` compilé
   dépassait la limite FR de 5000 (segfault possible bien plus
   loin) → `emit_rec.rs` : les fns auto-récursives émettent
   `juvimpl_<name>` + wrapper `juv_<name>` à compteur de
   profondeur **thread-local** (sûr sous `pmap`) qui pose
   `juv_err=7` → « récursion trop profonde (max 5000) ».
4. **Valeur corrompue imprimée avant l'erreur** — `print(sumd(x))`
   en C évaluait l'arg (erreur posée) puis imprimait le déchet.
   `print` natif lie l'arg dans un bloc `({...})` puis teste
   `juv_err` : rien n'est émis en cas d'erreur — parité exacte
   avec l'interprété (stdout vide, message FR sur stderr, rc=1).
5. `juv_err` déclaré après les helpers préambule qui l'emploient
   → remonté (ordre des déclarations C).

**Version 0.1.2** — une ligne `Cargo.toml [workspace.package]`
(SSOT déjà en place : `.iss` via `/D`, `mk_deb`/`mk_run`/`install.sh`
par grep, extension IDE par `CARGO_PKG_VERSION`), liens
README/WIKI/TRACKING synchronisés.

Tests : golden 17/17, cgen_tests 11/11, emit_tests 18/18,
workspace `cargo test --release` 81 suites 0 échec.

## Salve « perf — module entier natif + cache dll » (session perf)

Mission : battre Python 3.14 et Node 22 sur chaque bench sans rien
casser. Deux mécanismes livrés :

**`.cg.sha` — cache d'empreinte dll.** `cgsha.rs` (FNV maison) :
le C généré est haché ; `fresh()` court-circuite `build_lib` quand
la dll correspond au même source → le coût gcc (~500ms) ne se paie
qu'une fois par version du programme, jamais au run.

**`juv_main` — top-level compilé en C** (`emit_main.rs`, juv_cgen).
Si tous les statements exécutables du module entrent dans le
périmètre cristal (Assign/For-range/If/While/ExprStmt + `print` sur
types connus, nouvellement émis), `juv run` délègue le programme
ENTIER au natif : appels internes = appels C directs, zéro
marshalling. Sécurité sémantique : `class`/`import`/`def` décorés
en top-level → refus (effets de bord au chargement) ; `def`/`foreign`
purs sautés. Registre `__main` dans NATIVES ; `cmd.rs` appelle
`native_call("__main")` et saute l'éval quand présent.

Bug trouvé par les tests : `printf` Windows traduit `\n`→`\r\n`
(stdout mode texte) → `juv_bin()` force `_O_BINARY` (no-op POSIX).

Résultats mesurés (cette machine, release, cache chaud) :

| bench | VM avant | après | Python 3.14 | Node 22 |
|---|---|---|---|---|
| loop 2M | 240ms | **4.1ms** | 334ms | 118ms |
| calls 2M | 923ms | **2.8ms** | 543ms | 96ms |
| fib(25)×8 | 498ms | **12.2ms** | 300ms | 106ms |
| par pmap×8 | — | 26.8ms | mp 4110ms | — |
| tenseur 100k×20 | 2014ms | ~1800ms | 357ms | 138ms |

Juv sous Python ET Node sur loop/calls/fib. `par` garde l'avance
(pmap interprété → appels natifs). Reste : `cgen_hot` qui re-tente
les fns déjà natives, périmètre `juv_main` à étendre (str concat,
listes littérales, n-D tenseurs).

**Suite — `n_*` 1-D en C + `juv_pflt` fidèle.** `n_tensor([d], f64)`
(dims littérales constantes extraites à la compile), `n_mul`/`n_add`
list<float>×list<float> ou broadcast scalaire, `n_sum` → doubles
sur buffers `[err|len|cap|data]` malloc-és (helpers préambule :
`juv_nt1`/`juv_nmul`/`juv_nadd`/`juv_nmuls`/`juv_nsum`, err=6 =
« tenseurs de formes différentes »). Fill Int → refus (Juv crée
des Ints — coercer changerait le type des éléments). `juv_pflt`
réécrit : `%.1f` si entier (Display `{:.1}` de Juv), sinon plus
court round-trip `strtod` + **expansion décimale** (Rust Display
n'écrit jamais d'exponentielle — `%g` si). Codes natifs mappés
aux messages FR dans `cmd.rs` (3 requires, 4 ensures, 5 i64 neg,
6 shapes). Bug include : `<stdlib.h>` remonté en tête (strtod/
atoi/malloc étaient implicitement déclarés → conflit).

**tens 100k×20 : 2014ms → 24.5ms** (Python 357ms, Node 138ms) —
TOUS les benchs sous Python 3.14 ET Node 22. Golden 17/17,
cgen_tests 11/11.

Tests : cgen_tests 11/11, emit_tests 18/18 (`print` devient
supporté — `yield` le remplace dans les refusés + test positif
`prints_known_types`), golden 17/17, workspace vert.

**Rôle** : ce fichier conserve le **détail complet** de chaque salve
(mécanismes, mesures, fichiers touchés, « Reste » du moment) — la
matière qui rendait `TRACKING.md` illisible. L'état courant résumé
et la liste des choses à faire vivent dans **`TRACKING.md`** ;
le détail d'une entrée nouvelle s'ajoute **ici** à chaque salve
(section datée/numérotée en tête), et `TRACKING.md` n'en garde que
la ligne résumé.

**Lecture** : `- [x]` = fait **et testé** · `- [ ]` = pas encore fait.
Seule la case compte — pas de pastilles de couleur. Les sections
ci-dessous sont un instantané au commit `858fb86` (50e commit) —
les « Reste » cités l'étaient à ce moment ; l'état à jour des
ouverts est dans `TRACKING.md`.

Perf mesurée (i7-870) : fib(27) interprété 2.35s → parallèle **0.82s
(×2.9)** ; fib(25)×20 : 103s interprété → **0.69s compilé C (≈×150)**.
Rust stable-gnu, zéro dépendance externe, Apache-2.0.
Repo : github.com/fjjjuv/juv — commits signés `fjjjuv` uniquement.

## v0.1.1 — source unique de vérité pour la version

- **Problème** : `0.1.0` était écrit en dur dans 7 fichiers
  (`Cargo.toml`, `juv.iss`, `mk_deb.sh`, `install.sh`,
  `package.json` extension, `EXT_DIR` dans `ide.rs`,
  `juv_setup/Cargo.toml`) → risque d'oubli à chaque release.
- **SSOT** : `Cargo.toml` `[workspace.package] version = "0.1.1"`
  — tout le reste en dérive :
  - `crates/*/Cargo.toml` → `version.workspace = true`
    (`juv_setup` aligné) → `juv --version` via `CARGO_PKG_VERSION`
  - `juv.iss` → `#error` si `JuvVersion` absent ; nouveau
    `installer/build_iss.sh` grep Cargo.toml → `ISCC /DJuvVersion=`
  - `mk_deb.sh`/`mk_run.sh` → `grep '^version' Cargo.toml`
  - `install.sh` → `JUV_VERSION` env → tag `latest` via API →
    repli embarqué (le script est autonome chez l'utilisateur —
    pas de Cargo.toml là-bas)
  - `ide.rs` → `ext_dir()` = `fjjjuv.juv-language-<CARGO_PKG_VERSION>`
    + `pkg_json()` splice `"version"` du `package.json` embarqué ;
    `--remove` supprime tous les `fjjjuv.juv-language-*` (vieilles
    versions incluses)
- **Docs** : liens de téléchargement README/WIKI passés à
  `…/latest/download/<asset-0.1.1>` ; checklist release = bump
  Cargo.toml → `sh installer/release.sh` (builds → packaging →
  release → assets → gist → réinstall — tout automatisé).

## `juv ide` n'écrit plus jamais `workbench.iconTheme`

- **Bug** : `juv ide` (et donc tous les installateurs qui
  l'appellent) écrivait en dur `"workbench.iconTheme": "juv-icons"`
  dans le `settings.json` de chaque IDE détecté. Or le thème
  `icon-theme.json` ne définissait des icônes QUE pour `.juv` →
  tous les autres fichiers perdaient leur icône de langage
  (explorateur = icônes génériques partout).
- **Fix `ides.rs`** : `enable_icon_theme`/`post_install`
  supprimés — l'install pose l'extension, point. `ide_remove`
  gagne `strip_theme` : splice texte qui retire l'entrée
  `"workbench.iconTheme"` **uniquement si sa valeur est
  `"juv-icons"`** (virgule suivante OU précédente absorbée, JSON
  reste valide) — un autre thème choisi par l'utilisateur n'est
  jamais touché. `juv ide --remove` nettoie donc les
  settings.json laissés par les versions ≤ précédente.
- **Contribution `iconThemes` retirée** (`package.json` +
  `icon-theme.json` supprimé, `ide.rs` allégé) — **justification**
  : un thème d'icônes couvrant un seul type de fichier masque
  toutes les autres icônes dès qu'un utilisateur le sélectionne
  à la main — laisser la contribution reproduisait le bug à la
  demande. L'icône `.juv` reste fournie par `languages[].icon`
  (onglet, sélecteur, explorateur — marche avec tout thème).
  Pour une icône dédiée dans l'explorateur : documenté —
  `material-icon-theme.files.associations` → `*.juv`.
- **Tests** `crates/juv_cli/tests/ide_tests.rs` (4) : install ne
  modifie pas settings.json (byte-identique), `--remove` retire
  l'entrée reliquat (milieu ET fin d'objet, JSON valide),
  préserve `vs-minimal` et tous les autres réglages.
- Docs sync : `editors/README{,_EN}.md`, `WIKI{,_FR}.md`
  (auto-config + dépannage), `TRACKING.md`, `README_FR.md`.
- **Artefacts rebuildés** avec le nouveau `juv` :
  `Juv-Setup-0.1.0.exe` (Inno), `.run` ×2, `tar.gz` ×2, `.deb` ×2
  (ELF musl x86_64 + aarch64 relinkés `rust-lld`+stubs).
- **Vérifié en vrai** : `juv ide --remove` a retiré le reliquat
  `juv-icons` des `settings.json` Code + Windsurf de la machine
  de dev ; `juv ide` réinstalle sans rien écrire (settings
  byte-identique). Golden 17/17.

## `.ipa` signé résolu + `.xapk` réel (CI macOS gratuite)

- **`.ipa` signé** (`bipa.rs`) — pipeline complet actif dès que
  `codesign` existe : stub C `juvapp_main` → `xcrun -sdk iphoneos
  clang -arch arm64` (+`libjuv.a`) → Mach-O → `codesign -fs -`
  (ad-hoc → TrollStore/jailbreak/AltStore re-sign ; identité réelle
  branchable) → `zip Payload/`. Hors macOS : abstention nommée +
  **workflow GitHub `juv-ios.yml` généré** dans `.github/workflows/` —
  runner `macos-14` gratuit fait checkout → rust target ios →
  `cargo -p juv_ffi` → `juv build ios` (qui signe) → artifact
  `ipa-signe`. Zéro Mac requis : push + télécharger l'artifact.
- **`.xapk` réel** (`bxpk.rs`) : zip `{manifest.json v2, *.apk}`
  via `zipw` — produit automatiquement après chaque `.apk`.
- **Bug réel corrigé** : `cargo -p juv_ffi`/`--bin juv` tournaient
  depuis le cwd de l'app (sans Cargo.toml) → `workspace()` dérive la
  racine depuis `current_exe()` (`<ws>/target/<prof>/juv`), env
  `JUV_WS` en surcharge ; appliqué à `bapk2` + `bx`.
- **Bug réel corrigé** : `aapt add` (cwd=jb) recevait le chemin apk
  relatif au cwd d'invocation → `file_name` seul.

## Artefacts multi-OS réels — apk signé, ELF Linux, ipa (SDK auto-installé)

- **SDK hôte auto-installé** (`jsdk`/`jsdki`, `~/.juvsdk`) : cmdline-tools
  Google → `sdkmanager` → `platforms;android-34`, `build-tools;34.0.0`,
  `ndk;26.1.10909125` (~2 Gio total, licences auto-acceptées). JDK 21
  déjà présent sur la machine détecté (`javac`/`keytool`).
- **`.apk` RÉEL signé** — pipeline classique sans gradle (`bapk`/`bapk2`) :
  `cargo -p juv_ffi --target aarch64-linux-android` (linker =
  `clang.exe` NDK direct — les `.cmd` batch explosent sur les chemins
  avec espaces) → `javac --release 11` (d8 ≤ class v64) → `d8` →
  `aapt package` + `aapt add classes.dex lib/arm64-v8a/libjuv.so`
  (chemins relatifs au CWD) → `zipalign -f 4` → `apksigner` avec
  keystore debug `keytool`-généré. **Vérifié `apksigner verify`** :
  v1+v2+v3 signés, 1,08 Mio, `AndroidManifest.xml` binaire +
  `assets/*.juv` + `libjuv.so` 2,4 Mo. Bug réel trouvé : javac exige
  `android.Manifest.permission.X` qualifié (corrigé dans `bkt`).
- **ELF Linux réel ×2** (`bx.rs`) : `x86_64-` et
  `aarch64-unknown-linux-musl` = self-contained rustup (rust-lld +
  std musl, zéro toolchain externe). Recette : `-C linker=rust-lld
  -C linker-flavor=ld.lld` + `~/.juvsdk/compat/lib{dl,m,pthread,rt,util}.a`
  archives vides `!<arch>\n` (musl : tout dans libc). Payload
  `JUVAPP1` append identique → `Ma_Calculette-*-musl` auto-extractible.
  Bug portabilité trouvé : `*const i8` au lieu de `c_char` cassait
  aarch64 (c_char=u8) — corrigé dans mtl/shmos/ffcall/ffstruct.
- **`.ipa` non signé** : `zipw.rs` (ZIP store minimal, zéro-dep) —
  conteneur `Payload/<App>.app/` réel lisible par zipfile ; signature
  Mach-O impossible hors SDK Apple (non redistribuable) — le seul
  vrai résidu. Bug trouvé : en-tête central ZIP mal structuré
  (5×u16 au lieu de 3×u16+u32) — corrigé, vérifié zipfile.
- **Reste** : `.xapk` (zip du .apk, trivial) ; test de l'apk sur
  appareil/émulateur ; `.ipa` signé exige Mac/Xcode ou service.

## Pont natif `libjuv` — apps natives réelles (M9.3 complété)

- **Pourquoi** : les lanceurs générés (Java/Swift) appelaient des
  natives inexistants — la pièce manquante était le runtime embarqué.
- **`juv_eval::appsession`** (124 l.) : `AppSession::start(dir,main)`
  → thread dédié 128 Mio : parse + pré-passe imports + fuites
  `'static` (g/rt/fns/resolve — une session vit autant que le
  processus hôte) → `run_module_body` (refactor de
  `run_module_inner` : `on_start` + corps, partagé) → **pompe à
  hooks** : chaque message du canal appelle la fn Juv du même nom
  si définie (erreurs → stderr, jamais fatales). `hook("on_pause")`
  /`stop()`/`Drop`. Boot synchrone : erreurs de chargement remontent
  en `Err` avant retour.
- **`crates/juv_ffi`** (`cdylib`+`staticlib`, zéro-dep) : API C
  `juv_app_start/hook/stop`/`juv_last_error` + symboles JNI fixes
  `Java_com_juv_runtime_JuvBridge_*` — **sans crate jni** : vtable
  `JNIEnv` lue directement (indices figés spec : 167 NewStringUTF,
  169/170 GetStringUTFChars/Release).
- **Générés** : `JuvBridge.java` (paquet fixe `com.juv.runtime` →
  noms JNI stables) + `JuvActivity.java` réécrit : `extractAssets`
  (assets → `filesDir/juvapp`, assets: read-only dans l'apk) →
  `JuvBridge.juvStart` ; `juvapp.h` bridging header iOS +
  `AppDelegate.swift` → `juv_app_start(Bundle.resourcePath)`.
- **Vérifié** : test e2e `appsession_tests` (2/2) — corps exécuté,
  `on_pause`/`on_resume` écrivent réellement, hook inconnu = no-op,
  boot error → `Err`. Suite complète verte, tailles ≤150.
- **Reste** : `libjuv.so` aarch64 = `cargo build -p juv_ffi
  --target aarch64-linux-android` (NDK requis — résidu outil hôte).

## DX livré + M9 livré — « tout À FAIRE codé »

- **DX.1 fs/path** (`juv_rt::fsfns`+`fscsv`) : `basename`/`dirname`/
  `extname`/`join_path`/`mkdir` (récursif)/`rm`/`cp`/`mv` (rename
  + fallback copie cross-fs)/`ls` (glob `*`/`?` maison)/`is_dir`
  + `csv_read`/`csv_write` (guillemets, `""`, delim optionnel).
- **DX.2 flux** (`juv_eval::hofx`) : `pmap`/`pfilter` réutilisent
  le pool M2 (`submit_scoped` — ordre préservé, saturation →
  inline comme `par`) ; `retry(f, n[, delay])` ; **`timeout(f,
  ms)` = deadline coopérative** (`deadline.rs` — AtomicU64 µs)
  vérifiée aux points de contrôle : entrée `call_fn_named`,
  `run_while`/`run_for` interpréteur, **back-edges VM**
  (`vm.rs` : saut `Jmp` arrière → check). Les builtins
  bloquants sondent via `set_dhook` : `sleep` par tranches
  50ms, `run_cmd`/`sh` en `try_wait` → **processus tué**
  (timeout dur réel). `memoize(f)` = `ClosureBody::Memo` +
  `__memo_f`/`__memo_c` dans l'env capturé — la récursion par
  le nom global passe par le cache (mfib(30) instantané).
- **DX.3 système** (`juv_rt::sysfns`) : `run_cmd`/`sh` →
  `{out,err,code}` ; `date`/`fmt_time` = ISO UTC (civil de
  Hinnant — std n'a pas de fuseau) ; `read_stdin`.
- **DX.4 http** (`rdl` + `httpw`/`httpc`) : `http_get`/`http_post`
  → `{code,body}` — `wininet.dll` dlopen Windows, `libcurl`
  dlopen Unix (abstention nommée). **Vérifié réseau réel** :
  `example.com` → 200/577o, `httpbin.org/post` HTTPS → 200.
- **M9.1** (`juv_cli::bman`/`blex`/`bscan`/`bgen`) : manifeste
  `app {}` = littéraux uniquement (parseur dédié — aucune
  exécution, sandbox par construction) ; scan multi-langages
  + garde-fou collisions de stems ; générateurs
  `AndroidManifest.xml` (permissions + `usb.host` + intent-
  filter `USB_DEVICE_ATTACHED`) et `Info.plist`
  (UsageDescriptions + messages custom dict + ATS réseau).
- **M9.2** (`pkg`/`build`/`bmob`) : `juv build windows|linux|macos`
  = **exe auto-extractible** — l'exe lit sa propre queue
  (`JUVAPP1` magic + u64 len + records nom/contenu) → extraction
  `.juvapp-<pid>/` → `main` du manifeste → run. **Vérifié e2e** :
  `Ma_Calculette.exe` (78 Mio) s'exécute et imprime le code
  embarqué. Cible étrangère → manifests générés + abstention
  nommée (cross-toolchain requise). `juv build android` →
  projet gradle **complet** : manifeste + `JuvActivity.java`
  généré (`bkt` — `requestPermissions` des perms du manifeste,
  `onCreate`/`onResume`/`onPause` → `juvLifecycle("on_start"|…)`,
  USB OTG `UsbManager.EXTRA_DEVICE`) + `build.gradle` +
  assets ; `ios` → `.app` + `Info.plist` + `AppDelegate.swift`
  (vraies signatures UIKit) ; SDK/Xcode absents → abstention
  nommée (exit 0, livrés).
- **M9.3** (`juv_rt::perm` + eval) : `has_permission`/
  `ask_permission` — routeur desktop honnête (libre→true :
  stockage/reseau/notifications/serial/usb ; gatée→false :
  camera/micro/gps/bt — les lanceurs natifs appellent l'API
  OS) ; `wired_open`/`wired_read`/`wired_write`/`wired_close`
  = série/USB via fichiers OS (`COM3`→`\\.\COM3`) ; hook
  `on_start` émis par `run_module_inner` avant le corps ;
  `juv dev` → probe `adb` + message nommé.
- **Reste** : résidus SDK-plateforme (`.apk` réel = gradle sur
  machine équipée, `.ipa` = Xcode, `juv dev` = adb,
  `on_pause`/`on_resume` = lanceurs générés) — documentés dans
  TRACKING « À FAIRE » (pas des bugs, des outils hôtes).
- **Vérifications** : 77/77 binaires, 16/16 golden (dx.juv
  ajouté), 3/3 `dx_tests` e2e (timeout tue, on_start, exe
  auto-extractible), 0 warning, tous fichiers ≤150 lignes.

## Ergonomie + M9 spec + F6 icône — chantier DX

- **Audit simplicité** (Partie 0, fil rouge = calculatrice) :
  déjà plus simple que Python → retour implicite (`def f: if c: e`
  — Python exige `return`), `if: expr` une ligne, **match
  destructurant** (`case [a,"+",b]` remplace `xs[0]`+dispatch),
  méthodes chaînées (`xs.push(4)`, `"a,b".split(",")`, `d.get`),
  zéro `if __name__`, erreurs en français. Cérémonie restante
  assumée : `mut` explicite (choix de lisibilité documenté) et
  `float()`/`int()` de conversion. Pas de sucre nouveau nécessaire
  — `examples/calc.juv` fait 21 lignes et passe sur les 3 moteurs.
- **`examples/calc.juv`** : REPL `input("> ")` → `match` sur
  `split(" ")` destructuré, `q`/vide pour quitter. Vérifié
  VM/`--seq`/`--no-vm` identiques.
- **`docs/architecture/04-packaging-mobile-desktop.md`** (M9) :
  manifeste `app {}` en syntaxe Juv sandbox, table permissions
  → Android/iOS/Windows/macOS/Linux (y.c. `wired` usb/serial),
  détection multi-langages + anti-conflits (namespaces, frontière
  mémoire i64, types, arch, cache incrémental `.juvbuild/`),
  recyclage UI (`ui=web` WebView native, `ui=native` traduction),
  pipeline `.so`/lanceur C minimal → apk/xapk/ipa/exe/app/Linux
  via SDK locaux (zéro dep dans le compilateur), `ask_permission`/
  `has_permission`/`wired_open`/hooks/`juv dev`.
- **F6 icône** : `editors/vscode/icons/juv-icon.svg` (J stylisé
  = flux de nœuds, cyan/ambre sur slate, lisible 16px) +
  `icon-theme.json` associé à `.juv`/`app.juv` + `languages.icon`
  (barre de langue auto) — doc d'activation dans `editors/README`.
- **TRACKING** : M9.1→M9.4 ajoutés dans À FAIRE (étapes
  incrémentales testables, iOS abstention nommée hors macOS) ;
  F6 mis à jour ; `examples/calc.juv` livré.
- **Reste** : M9.1 → M9.4 (spécifiés).

## T4-forçage — `JUV_GPU` : filtre manuel des backends GPU

- **Gap constaté** : l'adaptation était partout automatique
  (cœurs → pool/budget, backend GPU par dtype, mémoire device-
  local vs unifiée, HOT→cristal, `capable` par coût mesuré) sauf
  **un réglage manuel GPU** — impossible de forcer/couper un
  backend pour diagnostiquer ou contourner un pilote cassé.
- **`gpupick.rs`** : `JUV_GPU=vulkan|cuda|metal|opencl|off`
  (virgules/espaces admis, `off`/`none`/`0` coupent tout,
  valeur inconnue → warning stderr + auto complet — jamais de
  GPU coupé par une faute de frappe). `on(name)`/`pick(name, f)`
  filtrent la chaîne ; `gpu()` gate Vulkan à la source (couvre
  async + f32 gratuitement) ; `probe`/`device_name` déplacés ici
  (les flags debug reflètent le filtre : `JUV_GPU=vulkan` →
  `opencl=false` même si OpenCL est là).
- **Tests** `gpu_pick_tests.rs` (spawn `juv run`) : `off` →
  probe false + calcul CPU correct ; whitelist `vulkan` → les
  autres flags forcés false ; whitelist complète = auto ;
  `bogus` → warning + auto. Piège trouvé : les tests partagent
  `temp_dir` par pid → tag par test obligatoire.
- **Reste** : — .

## T4-Metal — 4e backend GPU : `objc_msgSend` + MSL, zéro toolchain

- **Solution au « impossible »** : Metal est Apple-only, mais sa
  conception permet le même patron zéro-dep qu'OpenCL — les
  sources **MSL** sont compilées **par le pilote** à l'exécution
  (`newLibraryWithSource:`), il suffit donc de dlopen
  `Metal.framework` + `libobjc.A.dylib` et d'appeler
  `objc_msgSend` (transmuté à la signature exacte de chaque
  sélecteur, patron rust-objc). `MTLCreateSystemDefaultDevice`
  est une fonction C directe — aucun bridge ni toolchain.
- **`mtl.rs`** : pont objc minimal (classes, sélecteurs, s0–s3,
  `sz2` pour `MTLSize`×2 par valeur, `ns()` NSString, `rel()`
  release, `objc_autoreleasePoolPush/Pop`) + probe → device +
  command queue + nom via `UTF8String`. Hors macOS : `libobjc`
  absente → `None` dès la première ligne — abstention propre.
- **`mtlsrc.rs`** : kernels MSL (`[[buffer(n)]]`, args scalaires
  en `constant uint&` via `setBytes:`) — miroir exact de
  `clsrc` : `jv_add`/`jv_mul`/i32/`jv_dot`/`jv_sum`, `SRC64` en
  `double` (fp64 absent de beaucoup de GPU Apple → build refusé
  → `lib64` = 0 → abstention f64).
- **`mtld.rs`/`mtlh.rs`** : pipelines cachés
  (`newComputePipelineStateWithFunction:`), buffers
  `StorageModeShared` (CPU-visibles → lecture `[buf contents]`
  directe = zéro copie sur mémoire unifiée Apple), encoder →
  `dispatchThreadgroups:` → commit → `waitUntilCompleted`.
- **`mtlops*.rs`** : entrées typées `ew32`/`ewi`/`ew64`/`red32`/
  `red64`/`dot64` avec **auto-validation CPU au 1er dispatch**
  (mêmes gardes `AtomicU8` que `clops`) — sur un vrai Mac le
  backend ne dispatch qu'après vérif réelle ; s'il est défaillant
  il s'abstient, jamais de mauvais résultat.
- **Chaîne** : `n_*` → Vulkan → CUDA (CC≥3.0) → **Metal** →
  OpenCL — Metal avant OpenCL car natif sur macOS (OpenCL y est
  déprécié depuis 10.14). `JUV_GPUDEBUG` affiche `metal=`.
- **Vérifié ici** : compile propre sous Windows (libs absentes
  → `metal=false` dans `[gpu]`), chaîne OpenCL intacte,
  75/75 tests + 15/15 golden. La validation hardware macOS est
  structurellement impossible sur cette machine — le code est
  borné par la garde d'auto-validation.
- **Reste** : — (les 4 backends couvrent toutes les plateformes :
  Vulkan Win/Linux, CUDA NVIDIA moderne, Metal Apple, OpenCL
  universel dont les vieux NVIDIA).

## T4 — GPU 3 backends : Vulkan + CUDA + OpenCL **vérifié hardware**

- **Bug majeur trouvé** : les hooks GPU (`juv_rt::set_thook`)
  n'étaient posés que dans `run_module` — or `juv run` passe par
  `run_module_at` → **tout GPU était CPU-fallback silencieux**
  (`gpu_probe()` = false toujours en `juv run`). Déplacé dans
  `run_module_inner` (partagé) → `gpu_probe()`/device réels.
- **CUDA** (`cu*.rs`, `cuptx*.rs`, `cud.rs`, `cops*.rs`) :
  API pilote `nvcuda.dll` via `sysdl` (zéro crate), PTX assemblé
  à la main `.version 6.5 .target sm_30` (ew f32/f64/i32, dot
  fma.rn, réduction partiels→somme hôte). Exige **CC ≥ 3.0** —
  la GeForce 210 (CC 1.2) s'abstient proprement : sondé, le JIT
  PTX sm_1x est mort depuis les pilotes 356+ (matrice
  `.version×.target` 32 combos → `mod_load=209` partout).
- **OpenCL** (`cl*.rs`, `clh.rs`, `cld.rs`, `clsrc.rs`,
  `clops*.rs`) : DLL vendeur trouvée par scan DriverStore
  (`OpenCL64.dll` — le `nvopencl.dll` de System32 n'est qu'un
  stub ICD sans les vrais `cl*`), compilateur C **dans le
  pilote** — aucun JIT PTX requis. **Vérifié sur hardware
  réel** : GeForce 210, `n_add32`/`n_mul32`/`n_sum32`/i32/
  `jv_dot`/`jv_sum` tournent ; 500 launches, RSS stable
  42,9 Mio, résultats exacts. f64 derrière `cl_khr_fp64`
  (absent sur 210 → abstention propre, CPU garde la main).
- **Dispatch** (`gpu.rs`/`gpu2.rs`) : Vulkan → CUDA → OpenCL
  par dtype ; `gpu_probe()`/`gpu_device()` = premier backend
  actif ; auto-validation CPU au 1er appel partout ; debug
  `JUV_GPUDEBUG=1` affiche les 3 backend live.
- **Metal** : framework Apple-only — impossible en principe sur
  Windows (ni lib à dlopen ni device) — hors scope matériel,
  documenté honnêtement, pas de code mort écrit.

## JS v18 — `export *` par nom + `export * as ns`

- `P` gagne `dir` (dossier source), `exports` (noms exportés),
  `depth` (borne 8 anti-cycle) — `jsp::file(src, dir)` →
  `parse(src, dir, depth)` interne renvoie `(Json, exports)`.
- `export_` pousse les noms : déclarations via
  `jsex::decl_names` (`Fn`/`Class`→name, `Assign`→cibles Name
  récursif), `default`, `{a,b as c}` (dst).
- `jsex.rs` : `export * from 'm'` → `child_exports` relit
  `dir/m.js` (parse récursif depth+1) → `jimp(m,_im,names)`
  → `n = _im.n` ; `export * as ns` → namespace `ns`. Échec de
  lecture/parse → namespace seul (repli v0). Noms dédupliqués
  (cycles).
- Fix : `export {a as b}` local émet `b = a` (sinon `b` absent
  du module → `_im.b` casse au ré-export).
- `suite` déplacé `jsp` → `jslbl` (ré-exporté) pour la règle
  ≤150 ; `mod_path` `p.nl()` dupliqué retiré.
- Test `js_v8_export_star` (dep.js + t.js) ; suite workspace verte.

## JS v17 — champs privés `#x`, `Symbol`, fix `m.set(k)` 1 arg

- `#x` : lexer `jsl.rs` — `#ident` fusionné au bras ident →
  `T::Id("_p_x")` (mangle privé ; `this.#n` → `self._p_n`,
  `#n = e` → champ `init` via `class_body` existant).
- `Symbol()` → `jsym(desc)` ; `Symbol.for(k)` → `jsym_for(k)` ;
  `Symbol.keyFor(s)` → `jsym_key(s)` — impl dans `jiter.rs`
  (compteur `AtomicUsize` pour l'unicité ; `_symf:k` déterministe
  pour le registre ; `keyFor` strippe le préfixe). Routing :
  `jsm2` callee `"Symbol"` ; `jsm4::named` `Symbol.for/keyFor`.
- Fix `m.set(k)` 1 arg : `mset` "set" émettait `vs:[Json::Null]`
  brut (pas un nœud `Const`) → `expr Python non supportée : ?` ;
  → `Const none` (JS `set(k, undefined)` ≈ `none`).
- Test `js_v8_priv_symbol` ; suite workspace verte.

## En un coup d'œil

- [x] **M1** — langage complet + interpréteur + parallélisme auto
- [x] **M2** — modules, méthodes, pool de threads, persistance JUVG2
- [x] **M3-v0** — réécriture de graphe (pliage constant, code mort) + e-classes
- [x] **M4-v0** — traces d'exécution + cristallisation (`--crystal`)
- [x] **E2/H4** — codegen C : fns numériques (int/float/bool) compilées,
  exécution native (×150) ; cristal auto dès que `.gspdb` existe (C8)
- [x] **C9** — déopt douce : signature inconnue → interpréteur + re-trace
- [x] **M5 TMAD v0** — format + builtins `buf_*` + lecteurs C/Python
  (zéro-copie via codegen = suite, voir "codegen au-delà de int")
- [x] **C6** — TCO : récursion terminale sans pile (trampoline)
- [x] **M6** — contrats `requires:`/`ensures:` (interprété + natif)
  + état `state:` persistant + erreurs causales (`← fn` en chaîne)
- [x] **M7** — ponts Python/Node (workers + objets distants) +
  interop T1/T2/T3/PPS v0 (shm zéro-copie, wasm, ruby/php, capable)
- [x] **M8-v0** — bignum (`big`, add/sub/mul/cmp >i64) + tenseurs
  `n_tensor/n_shape/n_get/n_add/n_mul/n_dot` (f64 contigus)
- [x] **H6-v0** — `site/index.html` + `GOVERNANCE.md` ;
  `juv bytecode`/`germe`/`metrics` livrés

## À FAIRE (ouvert, par priorité)

- [x] **Codegen C : listes + strings + retours** — listes v1 — `list<int>`/`list<float>` : params
  natifs = buffer `[err|len|cap|data]` (ABI i64), `xs[i]` borné
  (négatif ajusté, hors-limites → `err=1` → erreur FR), `xs[i]=v`,
  `xs.push(v)` (`cap` → `err=2` → retry buffer agrandi ×3, sinon
  erreur FR), `for x in xs`, `len` ; write-back post-appel dans la
  liste Juv. Signature `list<int>` homogène ; arité 0..=8 puis
  >8 (buffer args). Fait suite : params/retours `str` (+ concat
  `juv_scat`), retours `list<int>/<float>/<str>` (`ret_list`
  homogène, fix `join(T,T)=T`). **`list<bool>`/`list<str>` en
  entrée native prouvées** (marshal + emit couvrent les 4 types
  de listes — e2e : `first(list<str>)` et `tally(list<bool>)`
  cristallisées, `[cristal → 2 fn compilées]`). **`dict<K,V>` +
  `set<T>` en entrée natifs** : `dict<int|str,int|float>` →
  buffer paires entrelacées `[err|len|cap | k0,v0,…]` (cap en
  paires) — `d[k]`/`d[k]=v` (clé nouvelle → append, cap plein →
  err=2 retry), `k in d`/`not in`, `len`, `for k`/`for k,v`,
  write-back `BTreeMap` ; clé absente → `err=1` → "clé absente
  (code natif)". `set<int>`/`set<str>` → même en-tête, données
  triées (`in`, `for`, `len` — lecture seule). `sig_name`
  paramétré dict/set homogènes ; `parse_sig` split top-level
  (la virgule interne de `dict<int,int>` n'est plus un
  séparateur). `emit_dict.rs`/`emit_idx.rs` (emit_expr ≤150) ;
  helpers C `juv_dfind`/`dget`/`sin` (+variantes `S` char*).
  e2e `dict_set_compile_native` : 10 fns cristallisées, sortie
  ≡ interprété. **Structs en entrée** : dict dont les clés = un
  layout `foreign struct` déclaré → sig `struct:Nom` → `Ty::Struct`
  porte le nom ; param = buffer `[err | champs déclarés]` (ptr =
  base+1 — même convention `[i]` que foreign) ; `p["x"]` → slot
  (float = `juv_i2d`, champ `str` opaque refusé v0), `p["x"]=v` →
  écriture directe + write-back dict post-appel. Pré-scan
  `cgen_prescan` : les `ForeignStruct` du graphe sont enregistrés
  avant le codegen (le cristal précède l'exécution des stmts).
  e2e : `sum_p`/`bump` compilées (mutation visible), `first_letter`
  str → interprété. **Retours dict/set** : `return {k: v}`/`{e}`
  littéraux homogènes → `juv_rb` (paires entrelacées dict, ≤2048) ;
  passthrough `return d`/`return s` = ptr du buffer d'entrée →
  collection Juv fraîche au décodage (`DII/DIF/DSI/DSF`/`SetI/SetS`).
  `emit_ret.rs`+`emit_rcol.rs` (emit_stmt 251→194). e2e
  `ret_collections_native` : 7 fns, sortie ≡ interprété, dict
  hétérogène → interprété — + **champs `str` natifs** : lecture
  `p["nom"]` → `char*` (comparaison `==`, retour `-> str`),
  écriture `p["nom"] = s` → pointeur stocké, write-back décodé
  avant drop des `cstrs` (e2e : `est_vieux`/`tag` cristallisés,
  sortie ≡ interprété) — + **valeurs dict `str`/`bool`** :
  `DIS`/`DIB`/`DSS`/`DSB` (slots `char*`/0-1), marshal,
  write-back et `return {…}` littéral (e2e : 5 fns, `d[k]`,
  `d[k]=s`, `for k,v`, clé absente → erreur FR propre) — +
  **`set` retour de compréhension** : `{e for x in it if c}`
  → `juv_rb` (range/liste/set/clés-dict, borne 4096 → err=1,
  `emit_rcomp.rs` ; e2e : 3 fns, sortie ≡ interprété).
- [x] **C8 déclencheur v0.5** — `.gspdb` présent → `juv run` cristallise
  sans flag ; `--no-crystal` désactive **+ seuil de chaleur `HOT=8`** :
  une fn n'est compilée en C que si ses preuves `PRF` cumulées du
  `.gspdb` atteignent 8 (le JIT ne paie gcc que pour les chemins
  prouvés chauds — e2e : `sq` tracée 1× → 8 ms interprété sans
  gcc, `fib` 242K preuves → `[cristal]` natif). `.gspdb` pré-I-6
  sans `PRF` → pas de seuil (comportement historique).
  **`@static` + seuil configurable** : `@static` = décorateur
  contextuel compile-time (sauté à l'application, comme
  `requires`) — la fn devient candidate au cristal même sous
  `HOT` (sig monomorphe tracée toujours requise ; absente →
  warning `[@static]`) ; `JUV_CRYSTAL_HOT=N` ajuste le seuil
  (défaut 8). e2e : `sq` tracée 1× → compilée sous `@static`,
  `JUV_CRYSTAL_HOT=1` compile la fn froide.
- [x] **B8 `foreign` v0 + bloc multi-décl** — `foreign "lib":`
  suivi d'un bloc indenté de `f(a) -> ty` (Seq de Foreign). — `foreign "lib.dll": f(a, b) -> int`
  (une décl par ligne) : charge la lib, résout le symbole, lie le
  nom ; args marshalisés au runtime (int/bool valeur, float bits,
  str→`char*`, list<int>/<float>→buffer `[len|data]`) ; rets
  `int/float/bool/str/none` ; **callbacks Juv→C** : `Func`/`Closure`
  passé en arg → adresse trampoline `extern "C" fn(i64)->i64`
  (8 slots, synchrone, libérés post-appel ; le C rappelle Juv par
  pointeur de fonction — `apply_n(sq,5)`, `twice(sq,3)`=cb∘cb,
  closure capturant `glob` e2e). Fix : `native_call` relâche le
  verrou du registre AVANT l'appel FFI (callback réentrant
  `native_sig` = deadlock sinon). **Structs** : `foreign "lib":
  struct Point(x: int, y: float)` déclare un layout (champs
  int/float/bool/str ; registre `juv_cgen::structs`) ; dict Juv
  dont les clés str = le layout → buffer `i64*` des champs dans
  l'ordre déclaré (float = bits, str = `char*`) passé par pointeur ;
  `-> Point` = `i64*` décodé en Dict (`ffstruct.rs`). La décl
  `struct` doit précéder `-> Point` ; layout retrouvé par jeu de
  clés exact (premier déclaré gagne). e2e : dict→struct→dict,
  champ str, 4 erreurs propres. Reste : rien (FFI complet v0).
- [x] **M7 ponts externes v0** — réutiliser les modules existants.
  Fait : `foreign` C (libs .so/.dll — C/C++/Rust/Zig/Go-cshared/.NET
  natif) **+ `foreign "python:mod"`** (subprocess `python -c` JSON :
  `math`, `json`, `builtins`, modules pip installés ; noms validés
  anti-injection ; erreurs Python remontées en FR) **+ `foreign
  "node:mod"`** (`node -e` + `require`, `node:` natifs inclus).
  Fait aussi : **workers persistants** (un process `python -u` /
  `node` vivant, protocole lignes-JSON — fin du spawn ~30-40 ms/
  appel, état conservé entre appels) + **objets distants** :
  résultat non sérialisable → handle `__fobj/__foid`, `h.m(a)`,
  `h[k]`, `h[k]=v` routés au worker (`createHash().update().digest()`,
  `Counter.most_common()`, `StringIO`). Fait aussi :
  `h.attr`, `h(args)` callable (`__call__`), kwargs distants
  (`**kwargs` Python, dernier arg objet côté Node —
  `od.update(x=3)`, `itemgetter(1)` e2e).
  Reste : zéro-copie données (T1) ; ~~code Python sans
  runtime~~ = X1 livré (parseur maison → GSP).
- [x] **M6 suite** — fait : erreurs = arêtes causales (chaîne
  `division ← boom ← g ← f`) **+ contrats dans le codegen C**
  (`requires` → `juv_err=3` en tête, `ensures` → `juv_err=4` au
  return avec `result` lié — violation natif → erreur FR
  « code natif ») **+ `state` par instance de closure** (clé
  `fn | closure_idx<<32` dans `rt.states` — `mk()` ×2 → compteurs
  indépendants e2e) **+ erreurs persistées** : records
  `ERR|fn|sig|genre|n` dans `.gspdb` (comptées sous `juv trace`,
  cumulées entre runs — voir I-6). M6 complet.
- [x] **E2 suite — VM v0** — `juv run --vm` : `vmc.rs`/`vms.rs`/
  `vmx.rs` compilent les FnDef en `Vec<Instr>` (pile : Push/Load/
  Store/LoadG/Bin/Neg/Not/Jmp/JmpIfF-T/Call/Iter/Next/PopIter/Ret)
  + `vm.rs` = boucle dispatch ; `Call` délègue à `call_fn` (une fn
  VM en appelle une autre en natif — récursion directe) ; cache
  par index fn ; hors sous-ensemble (listes, kwargs, state, defs
  imbriquées…) → la fn reste interprétée (graceful, prouvé :
  `state:` + fib + for/else/break/continue dans le même run).
  e2e : fib(20)=6765, sumto filtré, while, compteur state.
  **Subset étendu** (`vmr.rs`/`vmw.rs`) : listes/dicts/sets
  littéraux, `xs[i]`/`xs[i]=v`, `o.attr`/`o.attr=v` (via
  `index_set`/`attr_set` extraits — mêmes helpers que
  l'interpréteur), `o.m(a)` (→ `method_val` : builtins + objets
  distants fobj), `and`/`or` paresseux (sauts + `ToBool`),
  ternaire, `a,b = xs`, `x = y = v`, `assert`, `raise`,
  `yield`, `expr?`, f-strings, `for a,b in d` (paires).
  e2e `--vm` ≡ interprété (ops paress./coll./chk/12/ok) **+
  `juv trace --vm`** : les traces de cristallisation passent
  par la VM (mêmes signatures — `call_func` les enregistre).
  **Fix scope interpréteur** (exposé par le débug VM) : corps
  `if`/`while`/`for`/`try`/`finally`/`with` exécutés dans l'env
  englobant — `t = 9` frais dans une boucle persiste désormais
  (famille Python) ; `except`/`match` gardent leur scope fils
  (`e` supprimé, captures jetées). **+ vague perf v1** (bug
  majeur corrigé : le hook excluait `skey>>32≠0` = TOUTES les
  fns — chaque `def` lie un `Closure(BoundFn)` → la VM ne
  tournait jamais, repli interpréteur silencieux) : **pile
  d'opérandes partagée thread-locale** (locals = fenêtre, zéro
  alloc/frame, `vmf.rs`), **appels VM→VM chaînés** (`Func` et
  `Closure(BoundFn)` — env capturé = home, `vmt.rs`), **`TCall`
  = TCO réelle** (frame réutilisée : `even(200000)↔odd` à pile
  constante), **peephole** `Load+Push+Bin`→`SBinK` /
  `Load+Load+Bin`→`SBin2` (`Nop` préserve les sauts), cache
  compilé `Vec<OnceLock>`. Mesuré fib(25)×8 release :
  interpréteur ~4.8s → VM **~2.1-2.5s** (≈2× ; debug : 17.8 →
  ~6s ≈ 3×). **VM = moteur par défaut de `juv run`** (`--no-vm`
  revient à l'interpréteur ; `juv trace` garde la VM opt-in) —
  3 fixes de correction sémantique : `fd.gen` bail (les
  générateurs restaient compilés → `fibs(8)` rendait none),
  retour implicite propagé (flag `last` dans `if`/`seq` +
  `endv` = Normal(None) des feuilles — `if c: 42 else: 7` rend
  42/7, `x = 1` en queue rend none), compile déterministe via
  `home_of(i)` (un FnDef capturé sous plusieurs envs).
  **Fast path appels** : `call_func` invoque `run_compiled`
  directement quand la fn est déjà compilée (saute sig-string,
  TC trampoline, partitionnement contrats) ; `Compiled.home`
  fige l'env de globales à la compile. Appels module→fn
  6.5µs→~1.3µs (nop(1M) : 14.7s → 2.6s), VM→VM ~295ns.
  Superinstructions : `CmpJ`/`CmpJK` (cmp+saut), `SBin2St`/
  `SBinKSt` (`s += i`), `SBinK`/`SBin2`/`SAddK`/`SDivK`,
  `IterRange` paresseux, `TCall` TCO mutuelle. **Inline cache
  `LoadG`** : `Func`/`Closure` mémoïsés par nom dans
  `Compiled.ic_*`, invalidés par génération `VGEN` (tout set
  bumpe — rebinding observé, e2e `f = g` → 2), armés sous
  `home` seul (caps différents = exact). fib(25)×8 ~0.58s.
  **Compile du top-level module** (`vmg::compile_module`) :
  le corps du script est compilé stmt-par-stmt comme une
  pseudo-fn (`is_top` : `Assign`→`StoreG`, var de `for`→
  `NextG`, `Ident`→`LoadG` — tout passe par l'env de
  globales) ; chaque stmt hors sous-ensemble →
  `Instr::Interp(node)` (repli granulaire, délègue à
  `run_stmt`). Garde cristal : `call`/`tcall` sautent le
  fast path si `crystal_on() && crystal_known(fn)` (flag
  `CRYSON` — coût nul sans carte active) pour que la
  déopt sémantique s'applique. Correctifs exposés :
  `for k,v` poussait la paire en slot mais `ToItems`
  dépile la pile (→ `Load(tmp)` avant) ; `Iter` gérait
  liste/str seuls → `iter_items` partagé + `IterP`
  (dict→paires, set) ; `ToItems` parité `bind_vars`
  (listes seules). modcall nop(1M) : 2.28 → **1.23s**.
  **Écritures globales sans alloc** : `Env::set`/`assign`
  font `get_mut` d'abord (clé réallouée qu'au 1er set ;
  `assign` fusionne contains_key+insert en 1 write-lock)
  — boucle top-level 225→~170ns/iter. **Fast path
  `Builtin`** (`vmt::call` + `vmg::fast_builtin`) : un
  `Builtin(nm)` non intercepté (hors HOF/capable/shm/
  getattr/isinstance/type ; `sorted`≠2 args ; `str`/`print`
  sans arg Object) dispatche `juv_rt::call_builtin` sur la
  SLICE d'args en place — zéro drain/alloc, chaîne
  foreign/hof/caps sautée sous le flag `EXTN` (marqué à
  chaque enregistrement foreign/cap/bridge — `ffcall.rs`
  scindé de `foreign.rs` ≤150). Appel builtin en boucle
  ~430→~325ns. Rebind `def len` correct (Closure →
  chemin normal), `sorted(l, key)` → HOF. **`def` racine
  → `Func` direct** : sous l'env racine (`env.is_root()`)
  le `def` lie `Value::Func(i)` + `set_home(i, env)` au
  lieu d'une `Closure` — les appels sautent
  `closure_body` (Mutex + clone Env) et `home_of` devient
  déterministe (aligne sur le chemin import/classe) ;
  defs imbriquées restent `Closure` (captures). Garde de
  parité : le bras `Func` entre `DepthGuard` comme le bras
  `Closure` (2 comptages/niveau — sinon la récursion
  non-terminale déborde la pile avant 5000 en debug).
  **Cache `compiled()` lock-free** : `[AtomicPtr; 4096]`
  de `&'static Compiled` (fuite volontaire — entrées
  immuables) + palier `HashMap` ; le chemin chaud d'appel
  = 1 load Acquire, zéro RwLock/OnceLock/Arc-clone
  (~45→~5ns). `run_at`/`call`/`tcall` prennent `&Compiled`
  direct — le `Cow<Arc>` disparaît (`cur` = référence
  copiée) ; `fenv` empruntée dans le fast path
  (`call_func`). Helpers `C` → `vmh.rs` (≤150).
  **`for` top-level → var en slot** (`vmfor.rs`) : si le
  corps de boucle ne peut observer l'env (pas de
  `Call`/`TCall`/`Interp`, pas d'accès `*G` sur le nom —
  scan rétrograde des ops émises), la var vit dans un
  slot scratch (`Next`) au lieu de `NextG`-par-itération
  (`env.set`) ; le `StoreG` de publication est émis aux
  deux sorties (fin normale et cible `break` — elles
  convergent au `PopIter`). Corps suspect → rollback
  complet + recompile en `NextG` (ops `truncate`,
  binding `slots` restauré). `C.used` = high-water de
  slots (les scratch retirés ne rétrécissent plus
  `nslots` — sinon `fr.set` déborde). Parité : valeur
  finale publiée (`print(i)` → 4), `break`→7, `else`
  inchangé, dict `k,v`/`continue` identiques no-vm.
  **Chemins numériques sans matérialisation** (`nump.rs`)
  : les 8 instrs chaudes (`Bin`, `SBinK`, `SBin2`,
  `SBin2St`, `SBinKSt`, `CmpJ`, `CmpJK`) lisent les
  opérandes PAR RÉFÉRENCE et sautent `apply_binop` quand
  les deux côtés sont int/float — plus de clone `Value`
  (32 B) ni d'`Arc` atomic ++ par op ; `None` → chemin
  général. Boucle arithmétique dense mesurée : 1417 →
  1058 ms (−25 %). Parité : mixte int/float, concat
  str/list (fallback), erreurs div-0/débordement
  identiques. **Flatten call** (`vmstk.rs`) : `Call` vers une fn
  compilée empile un record `Fsv` (pc/cur/cenv/base/fpos/iters) et
  continue dans LA MÊME boucle de dispatch — zéro récursion Rust
  par appel VM→VM ; `Ret`/`TCall→Ret` dépile et restaure (résultat
  poussé à `fpos`). `vmt::call` rend `Ck::Push` au lieu d'appeler
  `run_at` ; `Instr`/`Compiled` → `vmty.rs`, petits ops → `vmops.rs`
  (vm.rs ≤150). `run_compiled`/`call_vm` exigent `&'static Compiled`
  (module top : `Box::leak`). Mesuré : boucle d'appels 0.95 →
  0.59 s (−38 %), fib26 ~0.30 µs/frame. Parité : récursion
  mutuelle, `for` dans callee (iters suspendus au record), TCO,
  générateurs, exceptions et `MAXD` inchangés. Reste : registres
  typés (Int/Float directs dans les slots, sans enum `Value`).
- [x] **Lazy `for x in range(...)`** — un appel `range` inline
  dans un `for` itère PARESSEUX (start/stop/step évalués, i
  courant borné, `checked_add` anti-débordement) : la liste
  n'est jamais matérialisée — mesuré `for i in range(2M)` :
  **98.6 → 5.8 Mio RSS** (−94 %, résultat identique). `x =
  range(n)` reste une liste (sémantique inchangée hors `for`).
- [x] **F6** — grammaire TextMate `editors/vscode/` (VS Code,
  Sublime, TextMate…) — mots-clés, f-strings+interpolation,
  builtins, décorateurs, indentation auto.
- [x] **H6 v0** — `site/index.html` (vitrine : vision, jalons
  mesurés, trajectoire) + `GOVERNANCE.md` (principes, décisions,
  contrib). Reste : déploiement, docs API.
- [x] **M8 v0 — bignum + tenseurs** — `juv_rt::bigns`+`bigops` :
  entiers en chaînes décimales, `big(n)`/`big_str`, `big_add/sub/
  mul/neg/cmp` (signes corrects, 10^19 > i64 prouvé e2e) ;
  `n_tensor(shape)`, `n_shape/n_get/n_set/n_add/n_mul/n_dot`
  (listes imbriquées, broadcasting scalaire, matmul 2-D) ; division
  longue `big_div`/`big_rem` (tronquée C, div/0 → erreur FR) e2e
  **+ floats big v0** (`bigfns.rs`) : `bigf` canonise `-?d+(.d+)?`,
  `bigf_add/sub/mul/div/cmp` — mantisses entières via bigops,
  **arithmétique exacte** (`0.1*0.1`→`0.01`, `1/3`→20 décimales,
  précision `bigf_div` paramétrable ≤200). Reste : IR polyèdres
  (fondation GPU/T4).
- [x] **I-2 suite — coût appris v0.5** — sous `juv trace`, chaque
  nœud évalué cumule `CST|nodeid|ns` dans `.gspdb` (JUVG1+G2,
  section rétrocompatible, cumulée entre runs) : **nanosecondes
  CPU exclusives mesurées** — `Instant` autour du dispatch +
  pile thread-local qui soustrait les enfants (sous `--par` le
  total = CPU-temps toutes lanes, pas wall — l'unité honnête
  pour un coût ; e2e : fib(25) → 26.6 s CPU vs 3.2 s wall ≈
  8 lanes). L'extraction des e-classes (`egraph::rebuild`)
  choisit le membre **le plus brûlé par les traces réelles** =
  fonction de coût apprise, pas écrite à la main (`k` bouclé
  ×200 bat `-(-k)` ×1 → `-(-k)` extrait en `k`). `juv opt` /
  `run --opt` chargent `g.costs` du `.gspdb` compagnon — +
  `proofs`/`errs` désormais aussi (avant : jetées à ce chemin) :
  le score d'extraction croise le coût avec les preuves I-6 —
  membre `Call` → `coût × (1+PRF) / (1+ERR)` (`escore.rs`,
  une cible prouvée prime sur une équivalente fautive).
  **+ règles sûres ajoutées** : `a*b ≡ b*a` (purs — `*`
  commutatif en Juv : égal ou même erreur dans les deux ordres)
  et `0-x ≡ -x` (`Int(0)` seul : `0.0-x` rendrait un float) —
  `a+(-b)≡a-b` ÉCARTÉE (faux au bord : `a-a`=0 mais `a+(-a)`
  déborde sur i64::MIN) ; + fix `-(i64::MIN)` : panique Rust →
  erreur « débordement i64 (neg) » uniforme interp/VM/natif
  (helper `j_neg`, `juv_err=5`) ; + fix divergence `-true` :
  le natif refusait Bool→Int (`-true`=-1 vs erreur interp/VM)
  → le codegen refuse désormais `neg` sur Bool (fallback
  interprète → même erreur partout).
  Reste : exploration d'équivalences en tâche de fond
  ("s'améliore en dormant").
- [x] **I-4 PPS v0.5 — `capable(cap, arité, [specs])`** — lie
  TOUTES les impls dispo parmi `c:lib:sym[:ret]`, `python:mod.f`,
  `node:mod.f`, `wasm:f.wasm:f`, `ruby:Mod.f`, `php:f` — l'appelant
  ne nomme jamais le langage. **Re-resolution à chaud par coût
  mesuré** : chaque `call_cap` choisit — round-robin tant qu'une
  impl n'a pas 2 échantillons, puis argmin du coût moyen réel
  (ns CPU par appel — la localité est capturée : dll in-process ≫
  subprocess ; e2e : `c:pf.cg.dll:juv_sq` vs `python:math.factorial`
  → RR 25/120/25/120 puis converge `25`) **+ coûts persistés dans
  `.gspdb`** : records `CPC|impl|ns|n` (JUVG1) + section binaire
  finale (rétrocompatible) — chargés au run suivant, la sélection
  repart informée sans re-sonder (e2e : run 2 → 6× argmin direct)
  **+ re-sonde périodique** : 1 pick forcé tous les 64 appels
  convergés (les coûts peuvent dériver — l'argmin ne devient pas
  dogme). **+ fenêtre glissante `Cw`** : les coûts par impl sont un anneau
  des 8 derniers échantillons (`capsw.rs`) — l'argmin `pick` juge
  `wavg()` (récent), `capcost_load` seede la fenêtre (n_ants)
  → une impl qui dérive est rattrapée sans attendre la re-sonde
  1/64 **+ poids par localité explicite** : chaque spec liée porte
  sa classe (`c:`=1, `wasm:`=2, `java:`/`dotnet:`=3, scripts=4)
  et `pick` juge `wavg × loc` — une impl lointaine ne gagne que
  si son coût mesuré bat le facteur (e2e : dll vs worker ×4)
  **+ specs `java:`/`dotnet:` dans `capable`** (T3 utilisable).
  Reste : rien.
- [x] **I-6 suite — cristallisation complète** — fait : traces,
  `.gspdb`, codegen, déopt **+ `refondre(f)`** (décristallisation
  explicite : traces + registre natif effacés, re-trace possible)
  **+ "tester = typer" v0** : `juv test` exécute via `juv trace` →
  chaque test écrit `<f>.gspdb`, les signatures observées en test
  deviennent des signatures tenues (cristal enrichi à chaque
  passage) **+ preuves accumulées dans le GSP** : records
  `PRF|fn|sig|n` (appels réussis comptés) et `ERR|fn|sig|genre|n`
  (erreurs causales — M6) persistés dans `.gspdb` JUVG1+JUVG2
  (sections finales rétrocompatibles) et cumulés entre runs
  (e2e : 3 traces → `PRF|bad|int|6`, `ERR|bad|int|neg ← bad|2`)
  **+ comptage au `juv run`** : `PON` (atomique) activé seulement
  si un `.gspdb` existe — les preuves ne servent que persistées ;
  hit path sans alloc (maps imbriquées par fn, `get_mut` direct).
  Mesuré : ~0 % sans `.gspdb` (fib(25) 1.57 s), ~+10 % avec
  (2.1 s — et les fns cristallisées tournent déjà en C natif) ;
  merge incrémental relu/récrit dans le format d'origine (e2e :
  `PRF|sq|int|1` → `|3` après 2 runs) — **exploitées par
  l'extraction I-2** : `load_costs` charge `proofs`/`errs` et
  `escore::score` module `coût × (1+PRF)/(1+ERR)` par cible
  `Call`
  **+ fenêtre glissante `Pw`** : les 64 derniers appels par
  `(fn,sig)` en masque binaire (`pwin.rs`, bit=1 succès) —
  persistés `PRW` (texte+binaire), fusion ordonnée inter-runs
  (les récents chassent les anciens) — `escore` les préfère aux
  compteurs à vie : une cible qui déraille bascule en ≤64 appels.
- [x] **I-7 Germe v1 — binaire auto-adaptatif** — `juv germe`
  écrit `<f>.juvgerm` (manifeste JUVGERM : ts, cpu, nœuds, fns +
  blob `.gspdb` complet) **+ `juv eclore`** : restaure le `.gspdb`
  embarqué → le prochain `juv run` cristallise **pour ce CPU**
  (C8 auto — la spécialisation voyage dans la graine, la
  compilation se refait sur la machine cible ; warn si cpu du
  germe ≠ cpu local). e2e : trace→germe→eclore→run →
  `[cristal → 1 fn compilées en C]` — **+ mutation continue à
  chaud** : watcher scoped (`cgen_hot`) armé quand `.gspdb`
  existe ; `record_proof` pousse la fn dans `HOTPEND` au
  croisement de `hot()` (baseline + preuves du run — `cgen`
  juge désormais `cs+rt`, pas la baseline seule) ; le watcher
  régénère cristal en tâche de fond, dll nouvelle par
  génération (`_hN` — Windows verrouille les dll chargées),
  `native_sig` la voit à l'appel suivant. e2e : fn PRF=3<8 non
  compilée au départ, croise 8 au run → `[recristal à chaud →
  1 fn]`, sortie ≡ interprété.
- [x] **Juv-870 v0 — `juv metrics` + chiffres publiés** —
  `juv metrics <f>` : wall ms, cpu user/kernel, **pic RSS** via
  `GetProcessMemoryInfo`. Mesures publiées (i7-870, debug build) :
  fib(25) interprété **wall 2320 ms · pic 13.3 Mio** ; run avec
  cristal (gcc inclus) **wall 535 ms · pic 6.4 Mio** ; script
  simple **wall 4 ms · pic 5.6 Mio**. Overhead `metrics` ≈ 0 —
  même process. **+ bench par phase** : `load`/`cgen`/`eval`
  enregistrés dans `run` (1 lock par phase, ~0) et publiés —
  e2e : fib cristal `cgen 1135ms · eval 4ms · load 2ms` (gcc
  domine, le natif vole), boucle 2M `eval 10020ms · RSS
  98.6 Mio` (`range()` matérialise — profil mémoire visible).
  Reste : publication par jalon = règle continue (GOVERNANCE),
  phase `par` séparée si pertinent.
- [x] **T1 v0 — mémoire partagée nommée zéro-copie** (cahier I-3
  suite) — `shm_init("t", n)` / `shm_put` / `shm_get` : segment
  nommé `CreateFileMapping`/`shm_open`+`mmap`, header JSHM + n
  cellules i64 — **prouvé inter-processus** (writer + 2 readers :
  écrits/lus dans la même page, écriture croisée visible).
  **+ shm avec le worker Python** : module `juvshm` injecté dans
  `PYSCRIPT` (`mmap.mmap(-1, n, tagname)` = même objet OS que
  `CreateFileMappingW` ; POSIX `/dev/shm/<nom>`) — le code Python
  `import juvshm` lit/écrit LES MÊMES pages que Juv, zéro
  sérialisation (e2e : Juv écrit 4242 → Python le lit, Python
  écrit 777 → Juv le relit). Node : impossible sans addon natif
  (pas de mmap en stdlib — honnêtement hors portée) **+ blocs
  liste↔segment** (`shmblk.rs`) : `shm_put("t", off, [ints])`
  écrit `[len|data…]` en i64 bruts (memmove, pas de
  sérialisation), `shm_getlist("t", off)` relit — un 2ᵉ
  processus Juv voit le même bloc (e2e `shm_tests.rs` :
  writer tient le segment, reader relit `[100,200]`)
  **+ compteurs de référence** : u64 en header @16 —
  `shm_init` pose 1, chaque attachement +1, `shm_close(n)`
  détache (−1, unmap local, unlink si 0), `shm_refs(n)` lit
  le compteur, `shm_free(n)` force la libération (e2e
  cross-process : reader voit refs 2, son close laisse 1).
  Reste : layout Arrow/TMAD complet ; un processus tué sans
  `shm_close` laisse le compteur haut (limite connue).
- [x] **T2 v0 — `foreign "wasm:mod.wasm"`** — instantiate via le
  worker Node (`WebAssembly.Instance` côté JS, instances cachées,
  args i32/f64 JSON) : couvre Rust/C/C++/Go/C#/Kotlin compilés
  vers Wasm. e2e : `add(20,22)→42` sur .wasm 41 octets écrit
  main. **+ host Wasm maison zéro-dep** (`wasm/` : LEB128
  `rd`, sections `bin`, décodage cibles précalculées `dec`,
  exécution `run` + mémoire `ops2` + numérique `num/num2` —
  MVP : control/local/global/mem/numeric/conversions, pièges
  div0/débordement/troncature, instances cachées par fichier,
  mémoire+data persistante, plafond 64 Mio) : essayé d'abord,
  worker Node en secours (imports, opcodes hors sous-ensemble) ;
  e2e `fib(15)→610` récursif, `ld` data+mémoire.
  **+ imports hôtes WASI-lite** (`host.rs` : fonctions
  importées `fimps` précèdent les locales dans l'espace
  d'indices ; `wasi_snapshot_preview1.fd_write` écrit les
  iovecs mémoire vers stdout/stderr, `proc_exit` = arrêt
  propre ; `env.memory` accepté) : e2e `_start` → `fd_write`
  « hello ». **+ `-> str` wasm** : résultat i32 = pointeur
  NUL-terminé lu dans la mémoire de l'instance (convention
  C — host maison seul, Node n'a pas la mémoire ; erreurs
  propres ptr OOB / sans NUL). **+ mémoire exposée** :
  `wasm_read("f.wasm", off, len) -> str` /
  `wasm_write("f.wasm", off, s) -> int` sur l'instance
  cachée — l'écriture Juv est visible de l'appel suivant.
  **+ table funcref + `call_indirect`** : sections 4/9,
  sentinelles nulles, signature vérifiée — pointeurs de
  fonction wasm. **+ elems passifs/déclarés** : `table.init`,
  `elem.drop`, `table.get/set/size/grow/fill`, `ref.null/
  is_null/func` — la table se peuple à l'exécution
  (modules Emscripten/LLVM). **+ bulk-mémoire** : data
  passifs, `memory.init`, `data.drop`, `memory.copy`,
  `memory.fill`. **+ globales importées** : `wasm_setg(
  "f.wasm","nom",v)` (registre pré-instanciation ou écriture
  vivante), `__stack_pointer` = haut de mémoire par
  convention, zéro sinon. **+ multi-valeurs** : >1 résultat
  → liste Juv (`-> any`/`-> list`). **+ section `start`**
  (init interne à l'instanciation — trou de conformité).
  **+ fonctions Juv comme imports wasm** : `wasm_imp(
  "f.wasm","nom",f)` enregistre une fn Juv ; le module
  l'appelle via `call fidx` — interop bidirectionnelle
  (`imps.rs` : ctx/env en TLS pendant l'exécution wasm,
  réentrance `call_fn` ; e2e `run(21)→cb→double`→42).
  **+ tables importées** (`env.__indirect_function_table`
  Emscripten : limites de l'import si pas de table locale).
  **+ WASI-lite v2** (`host2.rs` : `clock_time_get`,
  `random_get` (RandomState+compteur), `environ`/`args`
  vides, `fd_fdstat_get`, `fd_seek`→ESPIPE, `fd_close`,
  `fd_prestat_*`→EBADF, `sched_yield` ; errno WASI).
  **+ ops post-MVP LLVM** : `return_call`/`_indirect`
  (0x12/0x13 = call+ret), sign-extension `extend8/16/32_s`
  (0xc0-c4), `trunc_sat_*` `0xfc 0..7` (NaN→0, bornes —
  `num3.rs`, comptage i128 pour u64). **+ `select`/typé**
  (0x1b/0x1c) et **`table.copy`** (0xfc 0x0e) — trous MVP.
  **+ exceptions** (`try_table`/`throw`, section 13 tags :
  clauses catch/catch_all, déroulement des cadres `Ctl.cs`,
  charge utile = arité du tag, non rattrapée → erreur FR —
  Emscripten C++). **+ multi-mémoire** (`mems` — espace
  indices importées ++ déclarées ; memarg bit 6 = memidx
  LEB, `memory.size/grow/init/copy/fill` memidx, data
  flag 2, `memory.copy` inter-mémoires ; WASI/mem API = idx 0).
  Reste : Component Model.
- [x] **T3 v0 — ponts managés génériques** — `langworker`/`langbridge`
  = patron worker généralisé : `foreign &quot;ruby:Mod.f&quot;` / `foreign
  &quot;php:f&quot;` (process persistant lignes-JSON, objets distants `h.m`,
  `h[k]`, `h.attr` inclus). **JVM** livré : `foreign "java:Classe"`
  (worker Java `java` single-file source, javac auto, classpath
  script, overloads par score, handles aller-retour).
  **.NET** livré : `foreign "dotnet:Type"` (worker C# compilé
  `csc.exe`, `Assembly.LoadFrom` pour les DLLs utilisateur, C#5).
  Reste : BEAM, Lua (pas de JSON stdlib — parseur maison), R, Julia.
- [x] **T4 v0 — Vulkan compute** (`juv_cgen` vk*/spv/gpu) — probe
  `vulkan-1`/`libvulkan` via `sysdl` (zéro crate), physdev avec
  file compute + `shaderFloat64` requis, chaîne complète :
  instance→device→queue→buffers storage host-visibles arrondis
  aux groupes de 64→shader SPIR-V **assemblé à la main** (`spv.rs`
  — `o[i]=a[i]±×b[i]` f64, 3 bindings, BufferBlock)→descriptors→
  pipeline→cmd→submit→readback. Hook `juv_rt::set_thook` posé
  par `juv_eval` (juv_rt reste feuille) : `n_add`/`n_mul` sur
  tenseurs de même forme flatten→GPU→reshape (`tensaux::flat`/
  `build_v`) ; tout autre cas → `ew` CPU inchangé. **Sécurité
  sémantique** : auto-validation au premier dispatch (résultat
  comparé au CPU — échec → GPU désactivé, jamais de résultat
  faux), file sérialisée (Mutex — vkQueueSubmit l'exige).
  Builtins `gpu_probe()`/`gpu_device()`. Sans device : probe
  `false`/`none`, fallback CPU transparent (sur i7-870 — pas de
  device Vulkan : chemin GPU vérifié par code, fallback e2e).
  **Fix latent** : `n_add(m,m)` deadloquait (double lock du même
  Mutex non-réentrant) → `Arc::ptr_eq` = un seul verrou par
  niveau (1-D et 2-D). **+ `n_dot` GPU** (`spv2`/`vkm`) :
  matmul 2-D `o[i·N+j] = Σ_k a·b` — une invocation par case,
  dims M/N/K cuites en OpConstant du module (zéro
  push-constants), boucle structurée phi/LoopMerge ; 1-D =
  1×K·K×1. Buffers a/b à taille exacte, `pipe_run` prend les
  ranges par buffer ; auto-validation matmul au 1er dispatch
  (MMTEST, [[1..4]]×[[5..8]]=[19,22,43,50]). Test structurel
  SPIR-V (labels/merges/phis/bound) + golden `tens`. Reste :
  réduction multi-pass/tuiles partagées, staging buffers
  dédiés, async/double-buffer, Metal (ABI C — pas de
  Rust-objc sans crate), CUDA idem, f32/int.
- [ ] **Docs/README** — permanent : tenir README + TRACKING à jour à
  chaque salve (README réécrit : vision méta-langage universel +
  architecture interop par couches — règle à respecter en continu).

## Vision X — l'« impossible » (recherche, pas promesse)

- [x] **X1 v0. Exécuter du code étranger sans son runtime à
  l'exécution** — `juv ingest f.py [--run]` : `python -c` parse
  `ast` → JSON tagué (`ingest/pyast.rs`) → **source .juv** émise
  (`ingest/stmt.rs`+`pyexpr.rs`) → même lexer/parser → même GSP →
  **même cristallisation C** (une fn Python-ingérée devient native
  Juv, prouvé : `sq` python → `[cristal → 1 fn compilées en C]`).
  Sous-ensemble : def/return/if-elif-else/while/for, ops arith+
  comp+bool+unaires, appels+kwargs, listes/dicts/slices/f-strings/
  ternaire, break/continue/pass/raise/assert, **classes** (héritage,
  `init`/`str` mappés), **try/except/finally**, **with**, compréhensions
  list/set/dict, lambdas, `*args`/`**kw`, global/nonlocal, del,
  **décorateurs** (`@d`), **yield + yield from** (→ `for _y in v:
  yield _y`), **match** (littéraux/captures/listes/gardes/`or` →
  `case a, b`, **`MatchClass` kwd** : `Point(x=0, y=y)` désucré en
  capture `_mcls` + garde `isinstance`/`==`/`__walrus` — fusion
  `and` avec la garde du case, e2e 4 bras ; positionnels =
  `__match_args__` refusés proprement v0), **async def + await** (→ sync — les ponts workers
  sont synchrones). `import` → warn + commentaire. **+ patterns
  `*rest` et mapping** (Juv étendu : `[a, *rest, z]` capture la
  tranche du milieu — `*e` splice aussi en littéral liste —
  `{"k": p}` matche les clés présentes ; e2e `[1,*r,4]→r=[2,3]`).
  **+ walrus `x := v`** → `__walrus("x", v)` : runtime lie `x`
  dans le scope courant et retourne `v` — paresse correcte (le
  walrus d'une branche non évaluée ne lie pas — e2e `0 and
  (z:=5)` → `z` inconnu). **+ parseur Python maison** (X1 —
  fin de la dépendance au frontend externe) : lexer
  indent-aware (`ingest/pytok*.rs` : Ind/Ded, escapes,
  f-strings re-lexées) → Pratt (`pypexpr*.rs`) → stmts +
  patterns match (`pypstmt*.rs`/`pypat*.rs`) → `Json` au
  format exact `pyast.rs` ; essayé d'abord, `python -c`
  en secours (`JUV_INGEST_PY=1` force l'ancien chemin).
  Golden-diff : toute la stdlib 3.14 top-level identique
  (succès et refus). **+ front-end JS** (`juv ingest f.js` —
  `ingest/js*.rs`/`jsp*.rs`, ~1900 lignes) : lexer `jsl`/`jls`
  (ops `??`/`?.`/`=>`, gabarits, ASI simplifié via `saw_nl`) →
  Pratt `jse*` (ternaire, `**` droit-assoc, postfixe) → stmts
  `jsp*` produisant le **même Json pyast** → émetteur
  `stmt::stmts` réutilisé tel quel. Couvre : `function`/classes
  (`constructor`→`init`, `this`→`self`), `for` C-style →
  `range` si canonique sinon while désucré, `for..of/in`,
  `do..while`, `switch` → `match` (cases vides groupés en
  `PO`, fallthrough refusé), `try/catch/finally`, flèches →
  `Lambda`/`Fn`, déstructuration `[a,b]`/`{k,j:n}`,
  `.forEach` → boucle, `new` → `C(…)`, renommages builtins
  (`console.log`→`print`, `.length`→`len`, `.map`→`map`…
  `jsm*`/`jsm2`), méthode inconnue → `Attr` (hors-chaîne,
  classes) ou `Sub` (en chaîne `?.`, dicts). **+ `?.`
  chaînage** : temporaires `_ocN` via `__walrus` + `IfExp`
  (nouvelle instr VM `Walrus` — bind `env` sans dépiler), accès
  lenient `o.get("k")` en chaîne (clé absente → `none` ≈
  `undefined`), `length`→`len` conservé. **+ `import` ES
  réel** (`jspi`) : `{a}`→`a=_im.a`, `* as M`→`import as M`
  (namespace suivi → `M.x` = `Attr`), `d`→`d=_im.default` —
  émis `import "m.juv"` + liaisons (`JImport`). **+ `for..of`
  destructuré `[k,v]`** → `for k, v` (l'émetteur `For` strippe
  les crochets `List` — répare aussi la sortie Python, `for
  [i,j]` était du .juv illisible). **+ `++`/`--` en expression**
  (postfixe `x++` → `(w(x,x+1)−1)` walrus, préfixe `++x` → `w` ;
  en `for` l'update est re-détectée → `Aug`, `range` canonique
  préservé) ; le walrus compilé écrit le **slot local** via
  `Dup`+`Store` quand la cible est locale (sinon `Walrus` env) —
  corrige `x:=v`/`x++` dans les fonctions. **+ bitwise**
  (`&`/`|`/`^`/`~`/`<<`/`>>`/`>>>` et `op=`) → nouveaux builtins
  `band/bor/bxor/bnot/shl/shr/ushr` (`numfns` — ints bitwise,
  sets inter/union/diff-sym, `ushr` = décalage u32 JS) : répare
  au passage l'émission **Python** des mêmes ops (`a | b`/`x |= 1`
  produisaient du .juv illisible). **+ `void e`/`typeof`/`async`/
  `await`** (→ none, `type()`, strip — ponts synchrones). **+
  `export` réel** (`jspi`) : `export <decl>` → déclaration,
  `export default e` → `default = e` (relu par `import d`),
  `export {a}`/`export *` → commentaire. **+ `||=`/`&&=`/`??=`**
  (`x ||= v` → `x = x or v` paresse natif ; `??=` → `IfExp`
  `is not none`) **+ `function*`/`yield`/`yield*`** → `def` +
  `yield` (`yield* v` → `for _y in v: yield _y` — émission
  existante) **+ `for ({k, j: n} of os)`** → `for _e in os:
  n = _e["j"] …`. **Correction partagée `BoolOp`** : `or`/`and`
  Juv → bool, Python/JS → valeur — l'émetteur replie en
  `IfExp` (`a or b` ≡ `a if a else b`) : répare `x = a or b`
  du côté Python aussi. **+ spread `{...o}`** → nouveau builtin
  `dmerge(d1, d2, …)` (dict frais fusionné gauche→droite —
  répare aussi `{**o}` Python, refusé avant) ; `[...a]`/
  `f(...a)`/`(...ns)` → `*` (déjà émis). **+ `catch {}` nu**
  (binding optionnel) **+ ASI post-`}`** : `if(x){y} stmt` sur
  une ligne est du JS valide (`boundary` accepte un `}` déjà
  consommé). **+ `delete`** (`jse3::delete_of`) : membre →
  `(del(o, k) is none)` booléen, index littéral → `a[i] = none`
  (trou JS — longueur préservée), `delete x` → `false`
  (non-strict) ; le tag `Del` était un no-op sur `o[k]`.
  **+ refus `?.x =`/`?.x op=`/`?.x++`** (SyntaxError chez node).
  **+ `Object.assign(t, s…)`** → `(t if update(t, dmerge(s…))
  is none else t)` — valeur JS correcte. **+ `export * from`**
  → `import … as _im` (namespace enregistré → `_im.x` = Attr).
  **+ gabarits `${}` avancés** : fix `skip_str` (`${"x"}`/`${`t`}`
  — le `}` après quote était sauté → « gabarit non fermé » ou
  panique slice), chaînes/gabarits dans `${}` (relexé récursif),
  multiligne (`\n` réel rééchappé), quotes `f"`/`f'` alternées
  par profondeur (`fstr`/`dict`/`boolop` → `pyexpr3`).
  **+ sémantique JS** (`jsfns.rs` rt) : `typeof` → `jstype`
  (noms JS number/string/boolean/object/function/undefined,
  pas les noms Juv de `type()`), `Number`/`parseFloat` →
  `jnum` (str→float, ""→0, bool→1/0, invalide→NaN — jamais
  d'erreur contrairement à `float`), `Boolean(x)` →
  `(true if x else false)` truthy, `String` → `str`,
  `Array.isArray(x)` → `type(x) == "list"` (`isinstance`
  exigeait une classe). **+ `JSON.parse`/`stringify`** →
  `jparse`/`jstr` (`jsonfns`/`jsonlex`/`jstrfns` — parser et
  dumper JSON maison, zéro-dep ; dict/list/str/num/bool/null).
  **+ `Math.floor/ceil/sqrt/round`** → `jint(f)` — float
  intégral → int (JS n'a qu'un `number` : `4` pas `4.0`).
  **+ méthodes composées** (`jsm3`) : `a.slice(lo,hi)` →
  `a[lo:hi]`, `a.sort()` → `(a if sort(a) is none else a)`
  (in-place exact), `a.reverse()` → walrus `w(a, reverse(a))`
  (rebind), `a.find(f)` → `(lambda _fl: …)(filter(f,a))`,
  `findIndex` → `index`/`-1` sur `map`. **+ spread `o.m(…a)`**
  — `jsm::args` manquait `...` (fix aussi `f(0, …a)`).
  **+ `() =>` zéro-param** (`arrow_params` sautait `()`) ;
  **+ `padStart`/`padEnd`** → `f * max(0, n-len)` ± `s` ;
  **`substring`** → slice ; **`flat`** → `reduce` (pas de
  compréhension multi-for Juv) ; **`map((v,i)=>e)`** →
  `[e for i, v in enumerate]` (cible `for a, b` — fix
  `Comp`/`tgt` partagé : le strip `List` manquait) ;
  **`parseInt(s,b)`** → `jpint` (préfixe, base 2..36, NaN) ;
  **`toString(b)`** → `jradix` ; **`toFixed(n)`** → `jfixed`
  (décimales fixes, pas `str(round)`) ; **`Array.from/of`** →
  `list`/`[…]`. **+ `Map`/`Set`** : `new Map()` → `{}`,
  `new Map(pairs)` → DComp, `new Set(l)` → `set(l)` ;
  `m.set`→update-wrap, `m.get`→`get`, `m.has`→`in`,
  `m.add`→`add`, `m.delete`→`del`/`discard`, `.size`→`len` —
  **gardés par `type(recv)`** (`jsm4::dual`) : dict/set →
  builtin, sinon appel d'attribut (une méthode de classe
  portant le même nom marche — `p.get()` e2e).
  **+ corps sans accolades** : `if (x) stmt`, `else` après
  `;` (`if (x) y(); else z()` — `else`/`while` cherchés en
  lookahead `P::clone`+`semi`, sinon `boundary` perd le
  terminateur), `do stmt; while`, `for(;;) stmt`,
  `for..of/in stmt`. `?.[` déjà couvert.
  **+ mutations JS** (builtins `jsmut.rs`, en place + retour
  JS) : `shift`/`unshift`/`splice`/`fill`/`lastIndexOf`/`flatMap` ;
  `replace`→`jrep1` (1ʳᵉ occurrence, `replace` Juv = `replaceAll`) ;
  `Math.*` transcendantaux + `random` → `jmath(op,…)` (`jint`-wrap) ;
  `Math.trunc`→`int` ; `Object.fromEntries`→`dcomp`, `hasOwn`→`in`,
  `freeze`/`seal`→identité ; `Date.now`/`new Date`→`now()` ;
  `Array(n)` nu→`[0]*n` (`arr_lit` partagé avec `new`) ;
  `instanceof` types JS → `type(x)` (`isinstance` cassait —
  `list`/`dict` ne sont pas des classes ; primitives → faux).
  **+ destructuring complet** (`jspd2.rs`) : `{x = d}` défauts
  (`get`+`IfExp` sur `none`≈`undefined`), `{a: n}` renommage,
  `{c: {…} = d}`/`{a: [x,y]}` imbriqués, `[m, , n]` trous→`_`,
  `for ({k, v = d} of …)` idem via `expand_obj` ;
  `o.k` → `get(o,"k")` (dict+objet, absent → `none` = `undefined`).
  Fixes transversaux : cibles `Assign` `[a,b]` → `tgt` (strip
  crochets — le parseur Juv refuse `[a,b] = v` ; répare aussi le
  chemin Python), `delete o.k` déplie le `get` de `prop`.
  **+ `o.k` agnostique dict/objet** (JS v9) : lecture `o.k` →
  `jget(o,"k")` (builtin eval-side `jsprop.rs` — dict → `get`,
  objet → champ local, primitif/none → défaut/none ; `null.x` →
  TypeError attrapable). Écriture `o.k = v`/`op=`/`++`/`||=`/`??=`
  → `If` gardé `jtype(o) == "object"` → `setattr` sinon `o["k"]`
  (`jtype` = type brut — `type` natif rend la *classe* d'un
  objet) ; lectures composées via `jget` (clé absente → none,
  requis par `??=`). `delete o.k` → `jdel` (dict → `del`,
  objet → champ = none). `{a, ...rest}` → `jrest` (dict moins
  clés listées). Destructuring sur objet (`{x} = inst`) idem.
  `jget`/`jdel` exclus du fast-path VM (`vmg::fast_builtin`).
  **+ JS v10** : `1_000`/`0xFF_F` séparateurs (lexer `dig`),
  opérateur virgule `(a, b)` → `jseq(*args)` + `cexpr` walrus
  (`a = b = c` en expression, `jse6`), `arguments` →
  `def f(*arguments)` + prologue `jget(arguments, i)`
  (défauts/rest exacts, `jsarg`), `a[i]` lecture → `jget`
  (hors-limites/négatif → none = `undefined` ; list/str index,
  dict clé, objet champ), `delete arr[i]` → trou `none`
  (longueur conservée), `setattr` clé via `str(k)` (`o[0]`).
  **+ JS v11** : `switch` **fallthrough exact** — `Match` gardé
  sans fallthrough, sinon `for _swo in range(1):` + drapeaux
  `_swf`/`_swm` (`jsp5` ; parse/Match déplacés `jsp4` ; le
  `break` interne sort du `for` — limite : `continue` dans un
  case frappe le `for` interne) ; `let f = function…` /
  `let C = class [N]` → `def`/`class` nommés (`rhs_named` +
  `class_body` factorisé — expressions nommées internes
  consommées). Reste refusé : `function`/`class` en expression
  hors `let` (IIFE), `o.m: function` membre d'objet.
  Écart connu : `typeof null` → "undefined" (`none` couvre
  null **et** undefined). Refus propres v0 (static/get/set,
  labels, `function`/`class` en expression hors `let`).
  Corpus e2e node-vs-juv vert (`tests/ingest_js_tests.rs`,
  `ingest_js2/3/4/5/6/7_tests.rs`).
  Reste : front-end Lua, ré-export par nom de `export *` (sans
  introspection des membres), getters/setters/static, itérateur
  `.next()` pas-à-pas (générateurs Juv eager), `delete a[i]`
  var → trou (`del` retire à la place).
- [ ] ~~X2. Tissu mémoire zéro-copie~~ → promu jalon **T1** (feuille
  de route interop — plus "impossible", c'est l'architecture).

## FAIT — jalons livrés

- [x] **M2 — modules** : `import "f.juv" [as n]`, `mod.f()`/`mod.X`,
  pré-passe = même graphe (dédup cross-fichiers), cycles OK
- [x] **M2 — méthodes** : `xs.push(4)`, `"s".upper()` (dispatch à
  l'exécution : module → membre, sinon desucre `name(obj, args)`)
- [x] **M2 — persistance JUVG2** : binaire maison (varints LEB128,
  magic) ; `juv trace` → `.gspdb`, `--text` → JUVG1 debug,
  `--crystal` lit les deux. SQLite écarté (zéro dépendance)
- [x] **M2 — pool threads** : `pool.rs` global (workers dormants),
  fallback inline anti-deadlock, `catch_unwind` ; fib(25) 3.4s→1.3s
- [x] **M3-v0 — réécriture** : `optimize(g)` pliage constant + code
  mort ; `juv opt`, `run --opt`
- [x] **M3-v0 — e-classes** : union-find + congruence (`a==b ≡ b==a`,
  `-(-x) ≡ x`), extraction canonique ; budget D6 (MAX_CLASS/
  MAX_ITERS/MAX_SIG_DEPTH)
- [x] **M4-v0 — traces** : `juv trace` enregistre les signatures par fn
  (records `TRC|fn|sig` dans `.gspdb`) ; monomorphe = cristallisable
- [x] **C9 — déopt douce** : signature inconnue sur fn monomorphe →
  `[déopt]` sur stderr + exécution interprétée + la trace cristal
  absorbe la nouvelle signature (fn devient polymorphe =
  re-cristallisation). Plus jamais de crash "cristal brisé"
- [x] **E2/H4 — codegen C** : crate `juv_cgen` ; fns `int` monomorphes
  → C propre → cc/gcc/clang → `.dll` chargée (LoadLibrary) ; dispatch
  natif si args Int sinon interpréteur ; `/` exclu (int→float),
  `//` = `juv_fdiv`, `%` = rem C ; fib(25)×20 ≈ ×150
- [x] **M5 TMAD v0** — format binaire auto-descriptif `TMAD1` (magic,
  dtype i64/f64, dims u64le, données contiguës ; `docs/tmad/SPEC.md`)
  + builtins `buf_write`/`buf_read`/`buf_info` (`juv_rt::buffns`) +
  lecteurs de référence `docs/tmad/tmad.h` (C) et `tmad.py` (Python).
  Prouvé e2e : Juv écrit → C lit (somme) → Python lit. Corruption →
  erreurs propres. Par fichier aujourd'hui ; mémoire zéro-copie =
  suite via codegen
- [x] **E2 v1 — codegen numérique** : params/retours int+float+bool,
  sigs mixtes ; **ABI int64_t universelle** (floats = bit-patterns,
  `juv_i2d`/`juv_d2i`) ; retour inféré par point fixe ≤8 passes
  (récursion mutuelle) ; `/` émis (int→float), `//`→`juv_fdiv`/`floor`,
  `%`→`fmod`, `**`→`pow` (int refusé, précision) ; vars typées à la
  pré-passe (réassign. d'un autre type refusée) ; **fix fallthrough**
  (chemins devant TOUS finir par `return` — `ends_return` : if/elif/
  else tout-retour accepté, `if` sans else refusé — Juv rendrait
  `None`, C `0`) ; arité 0..=4. e2e : `sq(2.5)`, `half(7)`→3.5,
  `scale(3,1.5)`, `sign` if/elif/else tout-retour cristallisé
- [x] **C8 v0 — cristal auto** : `.gspdb` présent → `juv run` compile
  sans flag ; `--no-crystal` désactive
- [x] **B8 v0 — `foreign`** : `foreign "lib": f(a,b) -> ty` —
  `juv_cgen::register_foreign` (même registre NATIVES que le codegen,
  libs multiples fusionnées) ; symbole lié en `Value::Builtin`,
  intercepté avant la table des builtins ; marshalling par kind
  runtime (Int/Bool/Float-bits/Str→CString/List→buffer) — `str` avec
  NUL interne refusé, types non passables = erreur propre FR ;
  `-> str` copie le `char*` retourné (mémoire côté C). Tag NodeKind
  56 en fin d'enum (compat .gspdb préservée). e2e : lib C compilée
  à la volée → `add2`, `halfb` float, `greet` str, `count`/`first3`
  buffer liste ; 4 erreurs propres (lib/symbole/arité/type)
- [x] **E2 v2 — listes natives v1** : `list<int>`/`list<float>` —
  buffer `[err|len|cap|data]` alloué par l'appelant (ABI i64) ;
  `xs[i]`/`len`/`for` + **mutation** : `xs[i]=v` et `xs.push(v)`
  bornés (négatif ajusté, hors-limites → `err=1`, cap → `err=2` →
  retry buffer agrandi ×3 — sûr car write-back seulement au succès) ;
  write-back post-appel dans la liste Juv. Traces `sig_name` portent
  l'élément (`list<int>`…), hétérogène/vide → `list` (non compilé) ;
  arité 0..=8 ; **fix env::assign** — affectation depuis un bloc
  imbriqué ≥2 niveaux avalée : remontée de chaîne complète.
  e2e : double_up/fill 300 push+retry/neg/oob-natif. Dette :
  `native.rs` 202 lignes → scinder
- [x] **M7 v0 — pont Python** : `foreign "python:mod": f(a) -> ty`
  — même syntaxe `foreign`, préfixe `python:` → subprocess
  `python -c` (args JSON stdin → résultat JSON stdout, pas de
  limite argv). `-> int/float/bool/str/none/list/any` ; `any` =
  forme auto (dict→Dict, int exact→Int). Noms `[A-Za-z0-9_.]`
  validés (anti-injection `-c`) ; `python`/`python3` résolus une
  fois ; exceptions → dernière ligne du traceback en erreur FR.
  e2e : sqrt/factorial/capwords/json.loads/dumps, 4 erreurs propres.
  **+ Node** (`jsbridge.rs`) : `foreign "node:mod"` — même protocole
  via `node -e` + `require("mod")` (natifs `node:crypto` inclus) ;
  e2e : randomInt/stripVTControlCharacters + erreurs propres
- [x] **M7 v1 — workers + objets distants** : `worker.rs` = moteur
  générique (process vivant, lignes-JSON, Mutex, respawn+retry) ;
  `pyworker`/`jsworker` = script + exe. Fin du spawn par appel —
  30 appels Python en ~0.2 s. **Objets distants** : `enc` n'envoie
  par valeur que les types JSON exacts ; le reste → `{"h":id}` →
  `Dict{__fobj,__foid}` intercepté avant desucre/index — `h.m(a)`,
  `h[k]` (`__getitem__`), `h[k]=v` (`__setitem__`), `h.attr`
  (`{"h","g"}` — `StringIO.closed` e2e), `o.apply` préserve `this`
  côté Node ; `print` affiche `<objet distant py#0>`. e2e :
  `Counter` (index/méthodes/mutation), `StringIO` stateful,
  `crypto.createHash→update→digest`. Ménage : `native.rs` scindé
  en `sysdl`+`native_call`+registre, scratch retirés du repo
- [x] **M6 v0 — contrats + state** : `requires:`/`ensures:`/`state:`
  = blocs contextuels (ident+`:`, pas de nouveau mot-clé — `x: ty`
  intact) en tête de `def` uniquement. `requires` re-vérifié à
  chaque appel (itérations TCO comprises) ; `ensures` après le
  corps avec `result` lié ; violation → erreur FR propre. `state:`
  = env persistant par fn (exécuté au 1er appel, liaisons et
  mutations survivent : compteur, accumulateur). NodeKind tags
  57/58/59 en fin d'enum + REQ/ENS/STA texte — compat `.gspdb`.
- [x] **C6 — TCO + mutuelle** : `return f(args)` où `f` = TOUTE
  fn nommée → `Flow::TailCall(TC{i,home,skey,args})` propagé
  jusqu'à `call_func_in`, dont le trampoline reboucle SUR LA
  CIBLE (frame par itération : fd/contrats/state/env retrouvés —
  `call_func_in` scindé en driver + `frame`). f↔g à pile
  constante : `even(200000)↔odd` prouvé e2e (garde 5000
  jamais atteinte — les hops n'empilent pas). Cibles : `Func`
  module ou `Closure` BoundFn (env capturé emporté) ; kwargs/
  spread → éval normale. Traverse `if/while/for/try/finally/
  match`. Machinerie `rt.cur_fns`/`CurFn` retirée (plus besoin
  de détecter « la fn courante » — toute cible nommée est
  trampolinable). Garde 5000 inchangée pour la récursion non
  terminale ; récursion terminale infinie = boucle légitime
  (=`while true:`). 20000 iters auto + mutuelles ok, pile
  constante

## FAIT — surface du langage (post-M1)

- [x] POO : `class C(B):`, `self`, `init`, héritage, `isinstance`, dunder `str`
- [x] Exceptions : `try/except/finally`, `raise`, clauses typées
  `except Classe [as e]:`, `except:` nu, `except e:` catch-all
- [x] `for/while...else`, `break`, `continue`, `return` nu + implicite
- [x] Params par défaut, kwargs `f(x=1)`, `f(*l)`, `*rest`, `**kw`
- [x] Décorateurs `@d` / `@mk(a)` sur def et class
- [x] `match/case` : littéraux, captures, `_`, listes, gardes, `case 1, 2:`
- [x] Fermetures réelles (def imbriqué capture l'env — BoundFn)
- [x] `global x` ; `with expr [as n]:` (protocole enter/exit)
- [x] `getattr/setattr/hasattr` ; générateurs eager `yield` ; `expr?`
- [x] Sets `{1,2}` + compréhension + union/inter/diff
- [x] I/O : read/write/append_file, read_lines, exists, env_var,
  sys_args, eprint ; temps : now/clock/sleep
- [x] Nums : ord/chr/hex/bin/oct/round/floor/ceil/divmod/sqrt/sign
- [x] Compréhensions list/dict/set, ternaire, `in`/`is`, slices
  `l[a:b:c]`, `**` `//`, `+=`…, unpacking, multi-assign, `assert`,
  `del`, lambdas, map/filter/reduce/sorted(key)

## Décisions figées (le "pourquoi")

- [x] **A** — Juv, Apache-2.0, `.juv`, signature `seq:` (parallèle
  par défaut, `seq` ordonne), cible : devs Python qui veulent la perf
- [x] **B** — famille Python, indentation, `mut` explicite, `none`,
  f-strings, 1 fichier = 1 module, annotations `x: int` lues non
  vérifiées, `requires/ensures` prévu syntaxe (M6)
- [x] **C** — valeurs par valeur, listes `Arc<Mutex>` partageables,
  déterminisme garanti (stress ×20), statements séquentiels
- [x] **D** — GSP = DAG hash-consé content-addressed + e-classes ;
  persistance binaire maison (SQLite écarté : zéro-dépendance)
- [x] **E** — backend v1 = interpréteur GSP ; v2 = codegen C (fait) ;
  ordonnanceur opportuniste ; debug `juv graph` / REPL
- [x] **F** — workspace cargo, parseur maison, CLI
  `run|graph|lex|test|repl|opt|trace`, tests unitaires + golden + stress
- [x] **H** — mémoire RAII Rust, `int` = i64 wrapping, str = chars
  Unicode, binaire `juv` unique
- [x] **C8 restants soldés** — seuil configurable `JUV_CRYSTAL_HOT`,
  `@static` explicite, callbacks Juv→C livrés (voir "À FAIRE").

## Nouveautés syntaxiques codées depuis M1

Retour implicite (bloc = dernière expr), `xs.push(4)`, persistance
REPL `save`/`load`, agrégats `sum/min/max/reverse/join/upper/lower`,
`--time`, garde anti-récursion (pile 64 Mo, erreur propre), slices
sémantique Python exacte, builtins `split/strip/replace/startswith/
endswith/sorted/enumerate/zip`, fix `not x in l`.

## JS v12 — `static`/`get`/`set` de classe + `jset`

- `static m()` → méthode sans `self` (appelable `C.m()` — déjà
  possible, méthode self-less callable via classe) ; `static x = e`
  → attribut de classe `x = e` (champ, `semi` ajouté — le `;` après
  la valeur n'était pas consommé) ; bloc `static {…}` → refus propre.
- `get x()`/`set x(v)` → `def get_x(self)`/`def set_x(self, v)` ;
  `jget` sur objet : champ local → getter `get_x` via `class_member`
  (MRO) + `call_method_named` (self injecté) → défaut ; `jset` :
  setter `set_x` s'il existe sinon champ direct. `get()` seul =
  méthode ordinaire nommée 'get' (non interceptée — `p.at(1)` = Id).
- **`jset(o,k,v)`** builtin eval-side (`jsprop.rs` + `env`) : dict →
  insertion `RtKey` ; liste → index, au-delà → extension de `none`
  (`arr[10]=v` JS allonge — `arr.length` devient 11) ; objet →
  setter/champ ; **classe → `class_env.set`** (`C.x = v` statique).
  Enregistré `builtins.rs` + `vmg::fast_builtin` false (ctx requis).
- `tail_of` (jsj2) : `If jtype/setattr` remplacé par `jset(o,k,v)`
  — plus simple, gère clés non-str et les setters.
- **Fix Juv `eval_class`** : `x = v` simple en corps de classe =
  attribut LOCAL (`cenv.set`) — `env.assign` globals-first faisait
  fuir un nom de builtin (`count = 0` écrivait au scope racine,
  `hasattr` → false et le builtin était écrasé). Répare `class A:
  len = 0` (sémantique Python) et `C.count` statique. Helpers
  membres sortis vers `member.rs` (fichier ≤150).
- Reste : `get`/`set` sur littéral `{get x()}`, bloc `static {}`,
  `super`, getters hérités via `set_x` MRO (fait — `class_member`).

## JS v13 — labels + `continue`-case + `+` JS (`jadd`)

- **Labels** : `lbl: stmt` → `try: class _Lb_lbl; class _Lc_lbl;
  <stmt> except _Lb_lbl: pass` (`jslbl.rs`) — `break lbl` → `raise
  _Lb_lbl()` (sort du try), `continue lbl` → `raise _Lc_lbl()`
  capturé par `try` *interne* au corps de boucle (absorbé = itération
  suivante). `lbl: {bloc}` via bras `{` nu de `jsp::stmt`. Classes
  sentinelles = labels imbriqués OK, propagation naturelle.
- **`continue` dans un case de switch** (chemin drapeaux `_swo`) →
  `raise _Lc_JCnt()` (`jscnt.rs`) ; post-pass `wrap_loops` enrobe le
  corps de chaque vraie boucle contenant le raise `try … except
  _Lc_JCnt: pass` (sauf `_swo` factice) ; `class _Lc_JCnt` en tête de
  fichier si utilisée. `cont_to_raise` saute les corps de boucles
  imbriquées (leur `continue` leur appartient). Écart « continue
  frappe le for interne » résolu.
- **`+` JS → `jadd(l,r)`** (`jsadd.rs`, eval-side) : Str/List/Dict
  impliqué → concat texte JS (`"j"+1`, `[1,2]+3`→"1,23", dict→
  `[object Object]`) ; sinon `+` natif après coerce `none`→0,
  `bool`→int (`1+null`=1, `true+1`=2). Émis pour `+`, `+=`, `++`
  (helper `opset` dans jsj2) — `arr += [2]` → "12" fidèle JS.
- Tests : `js_v7_labels_switch_cont_jadd` (imbriqués + bloc + jadd) ;
  refus `lbl:` retiré de `js_refus`. Suite 66 binaires verte.

## JS v16 — objets hors `let`, imbriqués, `.next()`, ré-export

- **`x = {m(){}}` hors `let`** : hook `assign_obj` dans `jsp::stmt`
  (détection `Id = {` → `objcls`) — `x.m()`/`this.v` marchent.
- **`{a: {n(){}}}` imbriqué** : `objcls` récursif — sous-classe
  `_O_<nm>_<k>` collectée dans `pre` (émise avant la classe mère),
  `self.a = _O_nm_k()` ; `seen` forcé (un parent sans méthode propre
  mais avec sous-classe devient classe quand même).
- **Itérateurs** : `function* g` enregistré dans `P.gens` → `g()` →
  `jgen(g())` = dict `{_it: […], _i: 0}` (`jiter.rs` rt) ;
  `it.next()` → `jnext` via `dual` (`type=="dict"` → jnext, sinon
  méthode utilisateur — `class C{next()}` préservé) →
  `{value, done}` sticky ; `for…of` → `for v in jvalues(X)` (extrait
  `_it`, passthrough sinon — listes/strings inchangés).
- **`export {a, b as c} from 'm'`** : ré-export nommé → mêmes
  liaisons que `import {…}` (`names_brace` factorisé, `_im`
  namespace) ; `export {a}` local → no-op (déjà lié).
- Fix build : `pre` shadowait le préfixe get_/set_ → renommé `pfx`.
- Test `js_v7_objcls_iter` ; corpus `.next()` parité totale
  (`{value,done}` = dict Juv — ordre de clés BTree). Suite verte.

## JS v15 — regex `/…/` : moteur maison zéro-dep

- **Moteur** (`juv_rt`, 6 fichiers) : `jre.rs` types (`Re`/`Atom`/`Q`,
  flags `g i m s`, `ng`) + `parse` ; `jrep.rs`/`jrep2.rs` parseur
  (groupes `(…)`/`(?:…)`/`|`, `\d\w\s(+maj)/`\b`/`\xNN`/`\uNNNN`,
  classes `[a-z]`/`[^…]`/négées-escapes, quant `* + ? {n} {n,} {n,m}`
  + `?` paresseux) ; `jrem.rs` matcher backtracking récursif
  (positions par répétition, ordre greedy/lazy, snapshots de
  captures, ancre `^`/`$` multi-ligne `m`, `.` sauf `\n` sauf `s`,
  `i` insensible incl. classes) ; `jrefns.rs`/`jrefns2.rs` builtins.
- **Objet RegExp** = dict `{re, fl, source, flags, global,
  ignoreCase, multiline}` — `re.source`/`re.flags` lisibles via
  `jget` ordinaire.
- **Surface** : `jre_new`/`jre_test`/`jre_exec`/`jre_all`/`jmatch`/
  `jmatchall`/`jsearch`/`jreplace`/`jreplaceall`/`jsplit` (corefns +
  jsfns→jrefns) ; `exec`/`match` non-g → `[whole, g1…]` (JS-exec
  shape) ; `match` g → wholes ; `matchAll` → liste d'exec-lists ;
  `replace` regex → `$$`/`$&`/`$1-9`/`` $` ``/`$'`, `g`→toutes ;
  str→`replace` = 1ʳᵉ / `replaceAll` = toutes ; `split` regex →
  captures intercalées (JS) ; `s.match("a.c")` accepte un motif str.
- **Lexer** (`jslr.rs` + `T::Re(pat, fl)`) : `/` = regex si le token
  précédent non-Nl n'est pas un opérande (rien/op/`(`/`[`/`{`/mot-clé
  `return typeof case in of new delete void else do instanceof throw
  yield await`) — `x / y` reste une division, `= /re/` une regex.
- **Fix parse** : `quant` n'était jamais appelé après `(...)` →
  `(x)?`/`(x)+` cassés ; corrigé aux deux sites (`jre::parse` +
  `jrep::group`).
- Câblage : `jse4` atome `T::Re`→`jre_new` ; `jsm5::rem` routage
  méthodes (`test exec match matchAll search replace replaceAll
  split`) ; `new RegExp`/`RegExp(…)`→`jre_new`.
- Test `js_v7_regex` ; corpus 2 vagues parité node (modulo formats
  d'affichage `none`≈`undefined`/`null`). Suite workspace verte.

## JS v14 — objet→classe, IIFE, `static {}`, `typeof` non lié

- **Littéral objet avec méthodes** (`jsobj.rs`) : `{x: v, m(a){B},
  get g(){B}, set s(v){B}, f: function(…){B}}` → `class _O_<nm>` +
  `o = _O_<nm>()` — `m`→`def m(self,…)` (`this`=`self` marche),
  `get_/set_` interceptés par `jget`/`jset` (v12), `f: function`→
  méthode `f`. Champs/shorthand → `self.x = v` dans `init`. Sans
  méthode → Dict ordinaire (try-parse sur clone de `P`).
- **IIFE** : `let x = (function(…){B})(a)` → `def _I_x(…){B}` +
  `x = _I_x(a)` ; nue `(function(){B})(a);` en statement →
  `def _iifeN` + ExprStmt (compteur `p.oc`). `rhs_named` (jspd)
  rend `Vec<Json>` (classe + assign).
- **`static {…}`** : stmts du bloc collectés dans `post` et émis
  APRÈS la classe (niveau module — `C.x` y est lié ; `class_body`
  prend `post: &mut Vec<Json>`).
- **`typeof x` non lié** → `jtypeof("x")` (`jsadd.rs`, eval-side,
  lookup `env` paresseux → `"undefined"` — JS ne jette pas).
- Tests : `js_refus`/`js_refus_expr`→`js_expr_fn` mis à jour
  (static/function-valeur/IIFE désormais supportés) ;
  `js_v7_objcls_static_typeof`. Suite 66 binaires verte.

## Lua v0 — front-end `.lua` (X1)

- **Lexer** `ll.rs`/`ll2.rs` (réutilise `jsl::T`) : `--`/`--[[ ]]`,
  `..`, `~=`, `==`, `<=`/`>=`, nombres hex/expo, strings `"`/`'`/`[[ ]]`,
  `nil/true/false/and/or/not`, `...` varargs.
- **Parseur** `lp.rs`/`lpe*.rs`/`lps*.rs`/`lpf.rs` : `block`/`stmt`
  dispatch ; Pratt (`or/and`→IfExp, `==`/`~=`/`<`/`>`, `..`→`str+str`,
  `not`/`#`/`-` unaires, `^`/`//`) ; `t.k`→`jget`, `t[k]`→`lget`,
  `t:m(...)`→`jget`+self, `t[k](...)`→`lget`.
- **Statements** : `local`/`local function`, `function f`/`t.a.b`/
  `t:m` (chemin → `jset` sur chaîne `jget`, `self` injecté),
  `if`/`elseif`/`else`, `while`, `for` num (`range`, pas négatif),
  `for` générique (`pairs`→`items`, `ipairs`→`enumerate` + `i=i+1`),
  `repeat until`→`while true`+`if(until)break`, `do`/`return`/`break`,
  multi-assign `a,b = e1,e2` (trous→none), `a[k]=v`→`lset`,
  `a.k=v`→`jset`, `op=` aug.
- **Tables** : `{v,…}`→List (1-base via `lget`/`lset`), `{}`/
  `{k=v}`→Dict ; `#t`→`len`.
- **Runtime** `lfn.rs` : `lget`/`lset` — List/Str → `k−1` (hors
  bornes → `none` règle nil), Dict → clé directe. Routage
  `n @ ("lget"|"lset")` dans `call_core` — **fix** : le bras
  `starts_with('l')` interceptait `list`/`len` (régression
  `set_conversions` attrapée par la suite).
- **Bug parse** : `jn(x)` émet `Json::Num` brut → `?` sur bornes
  numériques ; fix `lps2` via nœud `Const` (`jnc`).
- Tests `ingest_lua_tests.rs` (tables/fns/ops + boucles/ctrl).
  Suite workspace verte (0 échec).

## C v0 — front-end `.c` (X1)

- **Lexer** `clx.rs`/`clx2.rs` (réutilise `jsl::T`) : préprocesseur
  (strip lignes `#`, `#define N <num>` → substitution `Id`→`Num`),
  `->`, suffixes `uUlLfF`, `//`/`/* */`, char littéraux.
- **Parseur** `cc.rs`/`ccs*.rs`/`ccsr.rs`/`cce*.rs`/`ccd*.rs` :
  `block`/`stmt` ; Pratt ; `p.x`→`jget`, `p->x`→`jget`,
  `p.x=v`→`jset` ; `++k`→`__walrus`, `k++`→`(walrus−1)` ;
  `struct P p;` → `p = {}` ; `int a[3]={…}`→List ; `a[i]`→`lget`
  (index 0-base natif C = 0-base `lget`).
- **Contrôle** : `if`/`else`, `while`, `do..while`, `for` —
  canonique `for(i=0;i<n;i++)`→`range` (accepte step `Assign` ET
  `Aug` ; `cop` compare noms de tags `Lt`/`GtE`), sinon
  while-désucre ; `switch`→chaîne `If` (`default` = `ore` le plus
  profond, fallthrough par concat des corps) ; `break`/`continue`/
  `return` ; ternaire→`IfExp`.
- **Types** : mots de type ignorés (`int`/`char`/`struct`/`unsigned`/
  modifiers) ; pointeurs `*`→réf opaque ; `printf`/`fprintf`→`cprintf`.
- **Runtime** `cfn.rs` : `cprintf` — `%d %s %x %f %c %%.` ;
  enregistré `builtins.rs` + `corefns.rs` (`n @ "cprintf"`).
- **Vocabulaire tags** (appris) : `If`/`While` = `test`/`body`/`ore` ;
  `IfExp` = `b`/`test`/`o` ; `Compare` ops = noms de tags (`Lt`…) ;
  `Dict.ks` = nœuds `Const` ; `For.tg` = nœud `List` ; bitops →
  builtins `shl`/`shr`/`bor`/`band`/`bxor`/`bnot`.
- **Bug Juv découvert** : un ifexp en position *condition* d'un
  autre ifexp → "bool non appelable" au run. Workaround dans
  `pyexpr3::boolop` (partagé tous front-ends) : `or`/`and` émettent
  la condition en `not(...)` — sémantique identique. Régression
  attrapée : `ingest_js3_tests` assertait l'ancienne forme texte →
  attendus mis à jour.
- Tests `ingest_c_tests.rs` (`c_v0_procedural`, `c_v0_members_assign`).
  Suite workspace verte (68 binaires, 0 échec).

## Rust v0 — front-end `.rs` (X1)

- **Lexer** `rlx.rs`/`rlx2.rs` (réutilise `jsl::T`) : `//`,
  `/* */` **imbriqués**, lifetimes `'a`→`Id`, raw `r#"…"#`,
  char `'x'`, suffixes num `u32`/`i64`/`f64` effacés.
- **Parseur** `rc.rs`/`rcs*.rs`/`rce*.rs`/`rcd*.rs`/`rct.rs`/`rch.rs` :
  `P` + `file` avec **pré-scan `impl`** (`scan_impls` → spans +
  noms de méthodes par type) ; flag `nosl` qui supprime `N{…}`
  littéral en condition `if`/`match` ; `fresh()`→`_dN` temps.
- **Stmts** : `let` (+ tuple → `_dN`+`Sub`), `if`/`while`/`loop`/
  `for pat in`, `match` stmt→`If` chain / expr→`IfExp` chain
  (`match_expr` ne re-consomme PAS `match` — atom l'a déjà fait) ;
  patterns `rcs5` (littéraux, `_`, ranges `lo..hi`).
- **Exprs Pratt** `rce.rs` : `&&`/`||`→`BoolOp`, `as T`→type
  **effacé**, `a..b`→`range`, `..=`→hi+1 ; `*`/`&`/`&mut`/
  `move`/`box`→passage ; `|…|`/`move |…|`→`Lambda`.
- **Items** : `fn` + **`tailify`** (dernière `ExprStmt`→`Return`,
  récursif via `If`/`match` finaux — retours implicites Rust) ;
  `struct N{…}`→`class` (champs `=none`, `init` positionnel) +
  méthodes `impl` fusionnées ; `impl` seul→class méthodes-only ;
  trait impls ignorés ; `enum` variants unit→consts `N_V`
  (`Dir::East`→`Dir_East`) ; `use`/`mod`/`trait`/`type` sautés ;
  `const`/`static`→`Assign` ; `pub` qualifié.
- **Macros** `rce2b` : `println!`/`eprintln!`/`print!`/`eprint!`→
  `rprintln`/`reprintln`/`rprint`/`reprint`, `format!`→`rformat`,
  `assert!`→`rassert`, `panic!`→`rpanic`, `dbg!`→`rdbg`,
  `vec!`→`List`.
- **Méthodes** `rmet` : `.push`/`.pop`/`.insert`(dict ou liste→
  `rinsert`)/`.remove`→`rremove`/`.len`/`.iter().enumerate()`/
  `.map`/`.filter` (ordre `(f, it)` eval-level)/`.collect`→id,
  `.unwrap`→`runwrap`, `.unwrap_or`→`IfExp`, `.is_some`/`is_none`→
  `!=`/`==` none, `.to_uppercase`, `String::from`/`to_string`→`str`,
  `N::new`→`attr`, `HashMap::new`→`Dict`, `HashSet::new`→`set()`.
  **Var→type tracké** (`p.tys`) : `p.sum()` où `p:P`→`p.sum()`
  natif si `sum` est méthode `impl` (sinon builtin `sum` volerait
  l'appel — fix `ty_record`+`smeths`).
- **Runtime** `rfn.rs`/`rfn2.rs` : `rprintln`/`rformat` (specs
  `{}`/`{:?}`), `rassert`, `rpanic`, `rdbg`, `runwrap`/`rerr`/
  `risok`/`riserr`, `rinsert` (dispatch dict k,v vs liste i,v),
  `rremove`, `rclear`, `rparse`.
- **Appris** : `from` est mot-clé Juv (`x.from` n'émet pas) ;
  `call_of` doit rendre le littéral directement (`Dict()()` =
  "dict non appelable") ; turbofish `::<T>` = run `<…>` sauté ;
  nouveaux builtins = **3 listes** (`builtins.rs` + `CORE_FNS`
  + bras dispatch `corefns.rs`).
- Tests `ingest_rust_tests.rs` (`rust_v0_procedural`,
  `rust_v0_methods`). Suite workspace verte (0 échec).

## VM : registres typés (Int/Float sans `Value`)

- `TSlot {i:i64, f:f64, t:u8}` (`vmty`) : `t` 0=canonique dans
  `v[]`, 1=i64 brut, 2=f64 brut. Registres indexés en **absolu**
  (`regs[base+s]`) — un `Vec<TSlot>` parallèle à la pile partagée
  `STK` → **zéro alloc par appel** (resize/fill amortis).
- `Fr.regs` (`vmi`) + accesseurs : `get`/`set` réécrits en lecture/
  écriture typée — TOUT le trafic slots (`Load`/`Store`/`Next`/
  `SBin*St`/`CmpJ*`) passe par là : conversion faite en un point.
  `iset` = écriture i64 directe (compteur `IterRange` → `Nx::I` —
  `for i in range` ne matérialise JAMAIS `Value`).
- `nump::slot_bin*` : `ra.t`/`rb.t` typés → `int_op`/`float_op`
  bruts (mixte int/float géré) ; sinon `get`+`num_binop`/`apply_binop`.
- Fenêtres : `vmt::call` zero-fill `[b2, e2)` (poison d'ancienne
  frame) ; `vmt::tcall`/`vmstk::ret` truncate+resize ; `vmf::REGS`
  thread-local parallèle à `STK` (même protocole `mem::replace`).
- `iter_*` extraits → `vmi2.rs` (≤150). Invariant : `regs.len() >=
  fr.top` ; `fpos >= top` appelant → `ret` conserve les registres.
- Perf debug : boucle while 3M `(s += i*i)` : ~4.4s → ~3.8s
  (**−10/15%**). Suite workspace verte (407 tests, 0 échec).

## I-2 : exploration d'équivalences en tâche de fond

- Règles d'équivalence **dans la signature** (`esig::sig_depth`)
  — pas de croissance de graphe : les formes équivalentes
  s'internent au **même** nœud → fusion native en une classe.
  Inconditionnelles uniquement (même ordre d'éval, pureté non
  requise) : `not(cmp)`→cmp inversé, `a+(-b)`→`a-b`, `0-x`→`-x`
  (entier seul, `0.0-x` préservé), `Ternary` cond niée → branches
  swap, `-(-x)`→x ; `*`/comparaisons commutées sur opérandes
  `escore::pure` seuls (impurs gardent l'ordre).
- `explore(g)` (`rewrite`) : `fold_map` → `EClasses::saturate` →
  `rebuild_map` ; retourne (graphe canonique, map **composée**
  ancien→nouvel id, nb classes). `optimize` = `explore.0`.
- `merge_explored` : transplant traces/preuves/errs/pwins/
  capcosts + `costs` traduites par la map (id source→canonique).
- `juv trace` : worker `explore` sur snapshot `g.clone()` pendant
  l'eval ; au join → graphe canonique + métadonnées persistées
  dans `.gspdb` ; report `[explore : N classes, M nœuds]`.
- Scissions ≤150 : `signature`→`esig.rs`, `rebuild(_map)`→
  `erebuild.rs`, `fold_binary`/`simplify*`→`rfold.rs`.
- Tests `egraph_tests` (+5) : `not_cmp_inverts`(3 paires),
  `not_cmp_inverts_impure`, `add_neg_is_sub`,
  `ternary_negated_cond`, `zero_sub_is_neg`. E2e `juv opt` :
  `u=a<b / v=b>a` fusionnés, `23→20 nœuds`. Suite : 411, 0 échec.

## M8 : IR polyédrique v0 (fondation GPU/T4)

- `poly.rs` : `analyze(g, root) -> (Vec<Nest>, Vec<Dep>)` —
  nids `for v in range(lo, hi, step)` à bornes **affines**
  (`Affine` = `c + Σ cᵢ·xᵢ`), refs `A[s1][s2]` (chaîne `Index`
  aplatie, lecture/écriture), `inner` = nids imbriqués.
- `poly2.rs` : `affine` (Int/Ident/±/*const — non-affine → None,
  nid « partiel » rapporté), `range_bound` (1..3 args, `step`
  `Int` ≠ 0, borne voit les vars **englobantes**), `ref_of`
  (`A[i][j]` → `subs=[i,j]` ; `obj` non-Ident → ignoré).
- `body_walk` : les `Index`/`IndexAssign` descendent dans leurs
  indices SEULEMENT — `A[i][j]` compte une ref, pas `A[i]` en
  plus (les indices internes comme `A[B[i]][j]` restent vus).
- `poly3.rs` : `deps_of` — paires refs même tableau → `W→R`
  (flow), `R→W` (anti), `W→W` (output) ; `dist` = différence
  constante des subs (termes égaux) sinon `None`. `report` =
  rendu `for i in [0, n) step 1` + refs + deps.
- CLI `juv poly <file>` — e2e : matmul `i→j→k [0,n)` avec
  `W C[i,j] R C[i,j] R A[i,k] R B[k,j]` ; fib `dist=[-1],[-2]`.
- Tests `poly_tests.rs` (6) : nid matmul, distances fib, borne
  non-affine rapportée, scalars ignorés, `range(1,n,2)`, borne
  sur var englobante. Suite : 417 tests, 0 échec.

## T1 : layout Arrow/TMAD typé + refcount résilient

- `shmt.rs` : bloc `['TM' | dtype | ndim | dims… | data…]` à
  `off` — dtype 1=i64 / 2=f64 (bits), dims n-dim, data
  row-major, auto-descriptif (`shm_get_t` reconstruit la forme
  sans la connaître). `shm_put_t` accepte scalaires et listes
  imbriquées rectangulaires ; mixte int/float → promotion f64.
- Deux passes (`shmt2`) : `scan` (dims stricts + dt — ragged
  `[1,[2]]` rejeté « non rectangulaire ») puis `fill` (data,
  promotion rétroactive couverte). `unflat` reconstruit.
- Registre de pids : header octets 24..63 = 5 slots u64 (CAS) —
  `claim_pid` à chaque attach (idempotent), `drop_pid` au close.
- `shm_sweep("t")` : pid mort → libère slot + `refs −1`.
  Liveness **conservatrice** (doute → vivant) : `kill -0` POSIX,
  `tasklist /FI "PID eq n"` Windows — via `Command`, zéro dep.
- Routage : `eval_stmt` intercept + `vmg::fast_builtin` gate +
  `builtins.rs` (3 listes comme toujours pour un nouveau nom).
- Tests `shm_tests` (+2) : `typed_block` (2-D int/float,
  scalaire, ragged/non-typé rejetés) + `sweep_dead_pid` (proc
  attaché tué → refs 2, sweep réclame 1). Suite : 419, 0 échec.

## T3-Julia v0 — `juv ingest f.jl` (parseur maison, zéro dep)

- 13 fichiers `crates/juv_cli/src/ingest/jl*.rs` (~1490 l.) :
  `jlx` (lexer `#`, `#= =#`), `jlp`+`jlpb` (P, `file`, `block`,
  `stmt`), `jlpe`/`jlpe2..7` (Pratt, routage builtins, atomes,
  postfixe, args/indices, infix+isa, stmt/assign), `jlps`,
  `jlps2..4` (if, while/for/let/try, fn+params, struct→class).
- Mappage : `a:b`/`a:s:b` → `range(a,b+1[,s])` (bornes incluses),
  `? :`→IfExp (then à bp 5 — `:`/`?` exclus, assoc. droite),
  `x isa T` → `type(x)=="…"`, `.op` → `n_add`/`n_mul` ou
  `map(lambda __e: __e op r, l)`, `v[i]`→`lget` (1-base, `end`→
  `len(v)`), `x.y`→`jget`, `f(x)=e`→Fn (Call sur Name), `;` kwargs
  = positionnels, `let`→assigns+bloc, `try`→Try `hs=[null|nom,
  body]`, `struct`→`class`+`init(self,f…)` (champs sans types v0),
  `[e for x in it (if c)]`→Comp, `enumerate`→`zip(1:len,v)`
  (1-base), `println(a,b)`→`print(str(a)+str(b))` (pas de sép).
- Divergences v0 : types `::` effacés, `//`→Div (pas de
  rationnels), kwargs `;`→positionnels, `.+` promote float via
  n_add, macros/`using`/`export`/`module` ignorés, `do`/
  constructeurs internes/`f(x...)`/`where` non supportés.
- Bugs corrigés en route : `?`+`:` conflit de précédence (then
  absorbait le `:` range) ; `jtypeof` attend un *nom* (typeof JS)
  → `type(v)` ; `println` routé `rprintln` (fmt `{}` Rust) →
  concat `str`; `enumerate` 0-base→`zip(range(1,len+1),v)`.
- Tests `ingest_julia_tests` (+2) : corpus fonction/ranges/dict/
  lset/ternaire/parse + items struct/while/let/try/comp/elseif/
  isa/broadcast/enumerate — sortie e2e exacte. Suite : **421**,
  0 échec.

## Salve — X1-R v0 (T3, parseur maison `rr*`) + fix assoc. Pratt

- Front R : `rrx` lexer (`#`, idents pointés `a.b`, `%x%`,
  `<-`/`<<-`/`=`/`->`/`->>`, backticks, `.5` nombre) ; `rrp`/`rrpb`
  (`{…}` ou stmt unique, `else` post-newline) ; `rrpe` Pratt +
  chaîne d'assign (`a<-b<-v` droite, `v->a->b` gauche) ; `rrpe2`
  atomes (`if`→IfExp, `function`→Lambda) ; `rrpe3` infix
  (`a:b`→range incl., `%x%`, `|`/`&`→BoolOp, `|>`) + postfixe
  (`[`/`[[`/`$`/`@`/`::`/`|>`) ; `rrpe4`/`rrpe5` routage
  (`cat`/`paste`/`substr`/`head`/`ncol`/`mean`/`names`/`unlist`/
  `seq*`/`rep`/`sort`/`is.*`/`as.*`/`sapply`+swap) ; `rrpe6`
  index (`lget` 1-base, `v[a:b]`→Slice, `lget` chaîné) ;
  `rrps`/`rrps2` (if/while/for/repeat→`while true`, `function`→
  Fn `tailify` retour implicite, `...`→`*args`, `k=v`→defs).
- **Bug Pratt trouvé** : ma convention bp (`rb<lb`) rendait
  TOUS les ops assoc. droite (`10-3-2`→9). Corrigé `rrpe`+
  `jlpe` (rb>lb = gauche ; `^`/`?`/`:` Julia restent droite/
  manuel). C `cce` et Rust `rce` (schéma `pr+1`) déjà corrects.
- Autres fixes : `->` jamais détecté (`starts_with('>')` sur
  `-`!) ; `sapply(it,fn)`→`map(fn,it)` (ordre Juv) ; `...`
  lexé `Id` en R (point dans les idents) ; `defs` Null brut →
  `Const` (crash `expr` — `jlps3` aussi patché) ; `v[a:b]`
  slice via détection `Call range` (R + Julia `jlpe5::slice_of`).
- Tests `ingest_r_tests` (+2) : corpus fib/for/lget/dict/paste/
  ternaire/sapply + items while/repeat/next/elseif/`->`/`a<-b<-v`/
  paste0/seq+by/rep/slices/substr/is.*/as.int/`[[`/k=v+`...`/
  if→lambda/`|>` — sortie e2e exacte. Suite : **423**, 0 échec.

## Salve — X1-Elixir v0 (T3 terminé, parseur maison `el*`)

- Front Elixir `.ex`/`.exs` : `elx` lexer (atomes `:a`, `..`,
  `<-`, `\`, `?a`, `|>`) + `elx2` (`num` préserve `1..5`) ;
  `elp`/`elpb` (dispatch stmts) ; `elpe` Pratt + `=`→Assign,
  `and`/`or`/`in` mots-ops ; `elpe2*` atomes (listes/tuples/
  `%{}`/`#{…}`/`not`/`!`) ; `elpe3` `|>`→routage `call_of` ;
  `elpe4`/`elpe5` routage String/List/Map/Kernel/Integer/`:math`
  (`tycmp` factorise `is_*`) ; `elps*` items `def`/`defmodule`
  (aplatis, `p.mods` strip `M.`), patterns multi-clauses→
  chaîne If (`subst_name` garde `when`), `case`/`cond`/`for`/
  `try`/`with`/`receive`, `fn`→Lambda, `&f/N`→Lambda `_aN`,
  `defstruct`→`class _s`.
- Fixes : `\` lexer 2-chars vs `param` ; corps de clause
  avalait le `pat` suivant (lookahead `expr`+`->`) ; `tailify`
  retiré des `case`/`for`/`with`/`then_else` top-level ;
  `List` clé `elts` ; `For.tg` brut ; `Try.hs` tableaux ;
  `IO.puts`→`print` ; `Enum.join` pipe 3-arg ; `with`→
  `__walrus`+`Sub(-1)` ; stubs `send`/`self`/`spawn`.
- Tests `ingest_elixir_tests` (+2) ; suite : **425**, 0 échec.
  Tous `el*` ≤150.

## Salve — T4 : réduction multi-pass GPU + dtype int (partie non bloquée)

- `spv3::reduce(half, n)` : shader `o[gx]=a[gx]+a[gx+half]` garde
  `gx<half`, `OpSelect` index-sûr + neutre 0.0 (zéro lecture hors
  bornes), HALF/N cuits en OpConstant par passe. Test
  `module_well_formed` (labels [30,45,70], 1 merge, 2 selects).
- `vkn::run_red` : ping-pong 2 buffers, log₂(n) soumissions
  `vkr::pipe_run` (binding 1 dummy), n→half→…→1, readback 8 octets.
- `gpu::red_f64` : auto-test RDTEST `Σ[1..5]=15` au 1er dispatch
  (échec → GPU mort pour le process, jamais de résultat faux).
- `n_sum(t)` builtin : hook `red` → `tensops::sum_t` CPU (Int si
  tout entier — parité), `builtins`/`T_FNS`/`GpuFns` 6-tuple.
- **dtype int** : `spv::shader_i` (OpTypeInt 32 signé, IAdd/IMul,
  stride 4, sans cap Float64) + `vki32::run_i` (éléments 4 o) +
  `gpu::ew_i32` (I32TEST) + `tensi32::flat_i32` (Int-only ∧ |v|<2³¹)
  + `tensg::ew_i32` (route avant f64 ; sortie →`build_v` Float =
  **parité `type()` CPU** — sinon `type(n_add(i,i)[0])` diverge).
- `tensg.rs` regroupe les 4 try_* (ew/dot/red/ew_i32) via
  `tensns::hooks()` — `tensns` repasse ≤150.
- Reporté & documenté dans TRACKING : staging device-local,
  async/fences, f32 (divergence précision/`type()` vs CPU),
  Metal/CUDA (zéro-dep). Non vérifiables ici : `gpu_probe()`=0.
- Test `tensor_n_sum` (+1) ; suite : **426**, 0 échec.

## Salve — T2 : Component Model v0 (`wasm/comp*`)

- `call.rs` : détection en-tête `\0asm 0x0d 0x00 0x01 0x00` →
  `comp2::ccall` ; corps extrait en `call_st(st,…)` partagé.
- `comp.rs` : types `Comp`/`CInst` (Real/Inline), décodeurs
  `nameattributes`/`semversuffix`/`sort`/`sortidx`, `resolve_core`
  + `inst_export` (alias d'instances Inline chaînés).
- `comp2.rs` : boucle de sections bornée (`r.need(sz)` par
  section — jamais de lecture hors trame) ; sec 1 → `bin::parse`
  (`mods: Option` — `inst_mod` consomme) ; sec 2 → `inst_mod`
  feuille (`with` → Err) + inline exports ; sec 5 → idem niveau
  composant ; `ccall` + cache `CCOMP` par path.
- `comp3.rs` : alias (`sort kind idx name` — `0x01` direct,
  `0x00` via inst_export, `0x02` outer noté), imports listés,
  exports `(core func)` reliés + `externtype?` spéculatif
  (retour arrière si l'entrée suivante ne s'ouvre pas).
- `run2.rs` : `inst` → `inst_mod(m, label)` factorisé (modules
  embarqués hors fichier ; `label` = clé globales).
- Hors v0 documenté : canon/ABI, `with`, instances composant,
  alias outer — notes explicites, jamais de résultat faux.
- Tests `comp_tests` (+2) : composant synthétisé octet par octet
  (add 20+22=42), erreur export-absent liste les vus, tronqué →
  Err propre, sec canon ignorée. Suite : **428**, 0 échec.
### T2 complet — with + canon/ABI + composants imbriques

- `with` dans instantiate core : `comp11::with_args` lit
  (nom_module, instanceidx) ; `comp6::with_map` resout les
  fimps/gimps du module sur les exports de l instance
  fournisseur (WPOOL) ; `run2::inst_link` recoit les tables
  liees et `Inst.link` les garde — `call.rs` route un appel
  importe vers le lien `with` avant le fallback host.
- `wlink.rs` : pool global `WPOOL` d instances liees
  (Arc<Mutex<Inst>> — Sync requis pour CCOMP) ; reentrance
  -> erreur FR propre, pas de deadlock.
- Composants imbriques : sec 4 stocke le binaire, sec 5
  `comp11::comp_insts` l instantie avec args `with` ->
  `provided` -> `comp2::parse_prov` recursif -> `CInst::Nested`.
- Canon (sec 8) : `comp4::canon` — lift (0x00) cree `CFunc` +
  execute via `comp9::call_func` ; lower (0x01) + resource.*
  notes. `comp5::types` : functype 0x40 -> `CT` primitifs ;
  defvaltype consommes (comp12) ; component/instance -> Err.
- ABI canonique (`comp9`) : params<=16 aplatis (string -> ptr+len
  utf8 ecrit via `realloc` dans `memory`) ; 1 resultat flat,
  sinon retptr ajoute aux params ; `post-return` appele apres.
- Alias tous sorts : `inst_sort` resout Inline/Real/Nested ;
  exports `ExVal` (Func/Core/Comp/Inst/Ty) + externtype annote.
- Tests comp_tests +4 : with inter-instances (run->7), canon
  scalars (42), canon string utf8 (he->3 octets), nested (42).
- run2 scinde : Ctl/br/throw -> run4.rs. Suite : 74 suites ok.

### T4 complet — staging + async/fences + f32 opt-in

- **staging device-local** (`vks.rs`) : `has_dl` sonde un type
  DEVICE_LOCAL non-HOST_VISIBLE ; `mkbuf_t(usage,dl)` + `run_st`
  — staging COPY_SRC|DST ecrit par le host, `cmd_copy` monte sur
  device STORAGE|COPY, compute device-local, `cmd_copy` redescend.
  `vkr::pipe_run2` enregistre copies+barrieres `pipe_bar`
  (TR_WRITE->SH_READ, SH_WRITE->TR_READ) dans le meme cmdbuf.
  Auto-choisi dans `gpu::ew_f64` si `has_dl`, direct sinon.
- **async/fences** (`vka.rs`) : `vkj` = Pipe+setup (extrait de
  vkr) ; `submit_ew` enregistre+soumet avec fence SANS qwait ->
  `Job` garde vivants bufs+shader+pipeline ; `job_wait` =
  wfences + readback + tout detruit. `gpu2::ew_f64_async` ->
  jeton u64 (table JOBS, Pending unsafe-Send justifie par le
  GUARD de queue) ; `await_tok` = wait+vec. `ATEST` valide le
  pipeline fence au 1er async via le chemin SELFTEST.
- **f32 opt-in** : `spv4` (shader_f32 + reduce_f32 — Float 32,
  stride 4, pas de cap Float64) ; `vkf::run_f` (4 octets) ;
  `vkn::run_red_f32`. `gpu2::ew_f32`/`red_f32` auto-valides
  F32TEST/R32TEST. Builtins `n_add32`/`n_mul32`/`n_sum32` :
  palier CPU `tensf32` arrondit chaque case f64->f32->f64 =
  parite bit exacte avec le shader ; `n_await`+`n_add_async`/
  `n_mul_async` via `tensj` (CPU = jeton resultat pret).
- vko : +`cmd_copy`/`pipe_bar`/`cfence`/`wfences`/`dfence` ;
  vkt : BufCopy/MemBarrier/FenceInfo + masques ; hooks GpuFns
  6->10 ; builtins.rs += 6 noms.
- Tests +1 (tensor_f32_and_async : bits f32 exacts, jetons,
  erreurs FR) ; e2e verifie : 0.1+0.3 -> 0.4000000059604645.
- Suite : 74 suites ok, 0 echec. GPU absent ici : chaque chemin
  s'auto-valide au 1er dispatch ou rend None -> CPU.

### M5 — zero-copie memoire via codegen (shm_tptr/shm_tinfo)

- `shm_tptr("t", off)` -> Int : pointeur brut sur la premiere
  case de donnees du bloc TMAD — l'ABI i64 `foreign`/codegen le
  passe tel quel a C qui indexe DANS le segment (aucune copie).
- `shm_tinfo("t", off)` -> `[dtype, ndim, dims...]` : l'appelant
  borne lui-meme (prod(dims) cellules ; dtype 1=i64, 2=f64 bits).
- `shmzt.rs` : header() valide TM+dtype+dims+bornes, erreurs FR.
- Test e2e foreign_tests : lib C `sum64`/`fsum64` lisent le bloc
  i64 et f64 EN PLACE via le ptr -> 100 et 4.0 ; case vide ->
  erreur propre. Invalide apres shm_close (documente).

### Fix majeur — retour implicite non cristallisable

- `emit_fn` exigeait `ends_return` = `Return` explicite : l'idiome
  canonique Juv (`def sq(n): n*n`, `if...else` terminal) restait
  SILENCIEUSEMENT interprete (cgen 0ms, zero fn emise).
- `ends_return` accepte `ExprStmt` (queue valorisee) ; nouveau
  `emit_tail.rs` : `stmts_tail` propage la position de retour
  dans `ExprStmt`/`If`/`Seq` ; la branche Return factorisee en
  `ret_val` (emit_stmt 208 -> 141 lignes).
- `If` sans `else` reste refuse (fallthrough = none, non codable
  en i64) ; queue `print` (none) refusee naturellement.
- Mesure (i7-870, release) : fib(25)x20 — VM seq ~1.65s ->
  cristal **eval 21ms** (x78) ; genere : `return (n * n);`.
- Test cgen_tests +1 (implicit_return_compiles : sq/sgn/dbl en
  natif, queue none reste interpretee) — 11/11.

### Juv-870 — mesures publiees (i7-870, `juv metrics`)

| Bench | wall | pic RSS | phases |
|---|---|---|---|
| fib(27) VM | ~200ms | 4.0 Mio | eval ~195ms |
| fib(25)x20 VM seq | ~1.65s | — | eval ~1.65s |
| fib(25)x20 cristal | 2.9s | 4.8 Mio | cgen 2.86s (gcc) + **eval 21ms** |
| tenseur 100k n_mul+n_sum x20 | 132ms | 13.1 Mio | eval 132ms |

Note : le cgen recompile via gcc a chaque run (~2.9s sur cette
machine) — la perf cristal se lit dans la phase `eval`.

## Publication v0.1.0 — installateur + release GitHub (dépôt privé)

- **Installateur Windows** `juv-setup.exe` (crate `juv_setup`, 5,5 Mo) :
  assistant console FR — licence affichée + acceptée, choix du dossier
  (défaut `%LOCALAPPDATA%\Programs\Juv`), extraction `juv.exe`+LICENSE+
  LISEZMOI+icône **embarqués**, ajout PATH utilisateur via `reg add`
  HKCU REG_EXPAND_SZ (pas de troncature setx), proposition `juv ide`.
  Testé : le `juv.exe` posé exécute des programmes.
- **Release `v0.1.0`** créée sur GitHub (privé) + asset
  `juv-setup-0.1.0.exe` téléchargeable ; **20 topics** max posés ;
  tag poussé. Aucun chemin en dur dans le code — audit fait.

## Salve — système de mise à jour (`juv update`)

- `juv update` : compare semver au canal de version public ; `--apply`
  télécharge `juv.exe` et le pose atomiquement (`juv.old.exe`, rollback).
- **Canal** : Gist public `latest.json` via `api.github.com/gists`
  (dépôt privé préservé — l'API releases exige un token, le raw du gist
  est caché CDN des heures → API Gist = seule source fraîche sans auth).
  Pages testé puis rejeté : feature payante sur dépôt privé (422).
- Notif passive 1×/24 h sur `juv run` (cache `~/.juv/update.flag`) :
  une ligne jaune, jamais bloquante — style rustup/deno.
- Download `--apply` : anonyme d'abord, fallback token credential-manager
  (repo privé). Testé en vrai : gist bumpé 9.9.9 → détection + notif OK.
- **Extension IDE vivante** : `extension.js` (Node natif, zéro dep) —
  activation `onLanguage:juv`, check 1×/24h via le MÊME flag
  `~/.juv/update.flag` que le CLI (mutualisé), notification IDE
  « Juv X.Y disponible » → bouton « Mettre à jour » lance
  `juv update --apply` dans un terminal (ou ouvre la release si juv
  absent du PATH). `package.json` gagne `main`+`activationEvents`.

## Salve — installateurs tous OS (v0.1.0)

- **Linux** : `juv-0.1.0-linux-{x86_64,aarch64}.tar.gz` (ELF musl statique
  5,2/4,5 Mo) + **vrais `.deb`** (`juv_0.1.0_{amd64,arm64}.deb`) fabriqués
  sous Windows avec `ar`+`tar` (`installer/mk_deb.sh`) — zéro dpkg.
- **`install.sh`** : installateur POSIX universel (Linux+macOS, style
  rustup) → `~/.local/bin` + PATH dans profile/bashrc/zshrc.
- **macOS** : `.pkg` universal (lipo arm64+x86_64) + tar.gz — buildés par
  `juv-release.yml` sur runner macos-14 (pkgbuild = macOS-only).
- **Windows** : Inno Setup (existant) + `juv.exe` nu.
- Workflow `juv-release.yml` : jobs linux+macos, upload `gh release
  upload` sur tag v*/dispatch. 7 assets publiés sur v0.1.0.
- Recette musl CLI : `RUSTFLAGS=-C linker=rust-lld.exe
  -C linker-flavor=ld.lld -L <stubs vides> -C target-feature=+crt-static`.
- **Auto-config totale** : `juv ide` écrit `workbench.iconTheme` dans
  le settings.json de chaque IDE (zéro action utilisateur) ;
  `juv ide --remove` désinstalle partout ; .iss : `juv ide` aussi en
  install silencieuse + `ide --remove` à la désinstall.
- **SDK tout-auto** : `jsdkj` — JDK portable Temurin 21 (Adoptium
  API) → `~/.juvsdk/jdk` si absent (`jdk_tool` le cherche avant
  JAVA_HOME/PATH) ; `rust_target_add` installe les cibles rustup
  manquantes (`aarch64-linux-android`, musl×2). Plus aucune étape
  manuelle pour `juv build android|linux`. URL vérifiée : 307→GitHub
  → 206. `unzip` tolérant : tar → unzip → Expand-Archive.
- **CI 3 OS (`ci.yml`)** : matrix windows+ubuntu+macos + job
  windows-gnu. A débusqué et corrigé 4 vrais bugs produit :
  `juv_setup` non compilable hors Windows (include_bytes du juv.exe →
  cfg gate + ordre build), `dlopen` refusait les chemins sans '/' (cristal
  silencieux sous Linux), `shm_open` recevait O_CREAT même en open
  (segment absent recréé → SIGBUS), payload pkg non exécutable (chmod
  0o755). Golden rendus portables (TEMP→TMPDIR→/tmp, séparateur join_path).
  macos-13 en best-effort (file gratuite).
- **Bouton ▶ Run dans l'IDE** : commande `juv.run` — barre
  d'édition (`editor/title/run`) + clic droit explorateur →
  sauvegarde + `juv run <fichier>` en terminal intégré.
- **Installateur `.run` auto-extractible** (`mk_run.sh`) : en-tête
  POSIX + tar.gz embarqué → `~/.local/bin` + PATH — le « un seul
  fichier » Linux à côté du `.deb` (GUI Software) et du `.pkg`
  macOS (CI release basculée macos-13 Intel — arm64 non inclu
  sur dépôt privé ; universal via cross rustc + lipo).
- **README : liens de téléchargement directs** `releases/latest/
  download/<asset>` par OS + lien global releases.
- **Assets v0.1.0 re-uploadés** (9) : tout contient bouton Run +
  fixes dlopen/shm/pkg. GitHub write API de retour (500 résolu).

## Salve i18n → v0.1.5 — tout en anglais

- **Commentaires** : ~519 fichiers traduits EN (8 crates, commits
  par crate) via manifests `.i18n/*.json` + `apply.py` (remplacement
  par n° de ligne, préservation indentation). Tests verts à chaque.
- **Erreurs runtime** : nouveau `crates/juv_rt/src/lang.rs` +
  macro `terr!(en, fr[, args])` (EN par défaut ; FR si `JUV_LANG=fr`,
  `juv lang fr` ou config). ~700 sites strings en dur convertis dans
  `juv_rt`/`juv_eval`/`juv_cgen`/`juv_cli` via `strapply.py` +
  `autotrans.py` + revue manuelle. `lang.rs` cli : `t(en, fr)`
  unifié (était inversé). `#[cold]` sink dans `terr!` pour garder
  les frames d'éval sous la limite stack des tests.
- **Cas spéciaux** : strings cfg-gated unix (`httpc`, `bipa`,
  `jsdkj`, `shmos/shmt`) ratées par les scans Windows — trouvées
  au cross-build musl ; `OnceLock<Result<C,&'static str>>` →
  `String` pour `terr!`. Noms d'API publics (permissions
  `stockage`/`camera`/`reseau`…) gardés FR — surface publique.
- **Tests** : ~644 lignes FR (commentaires + asserts/panics)
  traduites ; golden `.juv`/`.expected` EN (17/17) ; classes de
  test `MonErr→MyErr` etc. Workspace `cargo test` : 82 suites vertes.
- **Docs** : canoniques EN pour `api/builtins.md`, `architecture/
  00-04`, `tmad/SPEC.md` ; FR déplacé en `*_FR.md` + liens INDEX.
- **Release 0.1.5** : `sh installer/release.sh` — 9 assets +
  gist + réinstall locale. Binaire vérifié : `n_dot` mismatch →
  « different sizes » / JUV_LANG=fr → « tailles différentes ».
