# TRACKING — Juv : où on en est

**Lecture** : `- [x]` = fait **et testé** · `- [ ]` = pas encore fait.
Seule la case compte — pas de pastilles de couleur.

Perf mesurée (i7-870) : fib(27) interprété 2.35s → parallèle **0.82s
(×2.9)** ; fib(25)×20 : 103s interprété → **0.69s compilé C (≈×150)**.
Rust stable-gnu, zéro dépendance externe, Apache-2.0.
Repo : github.com/fjjjuv/juv — commits signés `fjjjuv` uniquement.

## En un coup d'œil

- [x] **M1** — langage complet + interpréteur + parallélisme auto
- [x] **M2** — modules, méthodes, pool de threads, persistance JUVG2
- [x] **M3-v0** — réécriture de graphe (pliage constant, code mort) + e-classes
- [x] **M4-v0** — traces d'exécution + cristallisation (`--crystal`)
- [x] **E2/H4** — codegen C : fns `int` compilées, exécution native (×150)
- [x] **C9** — déopt douce : signature inconnue → interpréteur + re-trace
- [x] **M5 TMAD v0** — format + builtins `buf_*` + lecteurs C/Python
  (zéro-copie via codegen = suite, voir "codegen au-delà de int")
- [ ] **M6** — `state{}`, contrats `requires/ensures`, erreurs causales
- [ ] **M7** — ponts vers langages externes (`foreign c:` puis subprocess)

## À FAIRE (ouvert, par priorité)

- [ ] **Codegen C : au-delà de `int`** — float, listes, strings,
  retours multiples. Prérequis pour que TMAD transporte de la donnée
  produite par du code compilé (puis zéro-copie mémoire, pas fichier).
- [ ] **C8 déclencheur** — cristallisation automatique (seuil de traces
  ou `@static`) ; aujourd'hui déclenchée à la main via `--crystal`.
- [ ] **B8 `foreign c:`** — bloc FFI déclaratif dans la syntaxe.
- [ ] **M7 ponts externes** — réutiliser les modules Python/Node/C
  existants. Réaliste : `foreign c:` (libs .so/.dll) puis pont
  CPython (subprocess ou embed) — **jamais** zéro-copie sur du code
  Python existant (exige CPython embarqué = dépendance). C'est
  l'interop "import ce qui existe" sans réécrire.
- [ ] **M6** — zone `state{}` délimitée, `requires/ensures`, erreurs
  comme arêtes causales du graphe.
- [ ] **E2 suite** — VM bytecode pour traces de cristallisation.
- [ ] **C6 TCO** — récursion terminale sans pile.
- [ ] **F6** — coloration syntaxique éditeur.
- [ ] **H6** — site + gouvernance (post-V1).
- [ ] **M8** — bignum, tenseurs.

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
- [ ] **B7/C4/C8 restants** — voir "À FAIRE" : contrats, `state{}`,
  déclencheur cristal auto, `foreign c:`

## Nouveautés syntaxiques codées depuis M1

Retour implicite (bloc = dernière expr), `xs.push(4)`, persistance
REPL `save`/`load`, agrégats `sum/min/max/reverse/join/upper/lower`,
`--time`, garde anti-récursion (pile 64 Mo, erreur propre), slices
sémantique Python exacte, builtins `split/strip/replace/startswith/
endswith/sorted/enumerate/zip`, fix `not x in l`.
