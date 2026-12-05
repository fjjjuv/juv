# TRACKING — Juv : état des décisions et du code

**État : ✅ M1 COMPLET — tout est tranché, tout est codé, tout est testé.**
`juv run|graph|lex|test|repl` fonctionnent. **83 tests verts.**
Perf mesurée sur i7-870 : fib(27) séquentiel 2.35s → causal **0.82s (×2.9,
zéro annotation)**. Rust stable-gnu. Apache-2.0.
Repo privé : github.com/fjjjuv/juv — commits signés `fjjjuv` uniquement.

Nouveau depuis M1 : **retour implicite** (bloc = dernière expression,
expression-orienté), `xs.push(4)` méthode-desucrée, `break`/`continue`,
persistance GSP (format JUVG1 + `save`/`load` REPL), agrégats
`sum/min/max/reverse/join/upper/lower`, `--time`, `?` suffixe parsé,
garde anti-récursion (thread 64 Mo, erreur propre), fix `else` après
corps inline, var de boucle persistée post-`for`.

M1.5 : **slices `l[a:b:pas]`** (sém. Python exacte, pas négatif),
**`in`/`not in`** (listes + sous-chaînes), **`**`/`//`** (pow
associatif droit, division plancher), **`+=`/`-=`/`*=`/`/=`/`%=`/`**=`/`//=`**
(desucrés), **dépaquetage** `a, b = [1,2]` et `for i, v in enumerate`,
builtins `split/strip/replace/startswith/endswith/sorted/enumerate/zip`,
fix priorité `not` (`not x in l` = `not (x in l)`).

Légende : `🟢 tranché + codé` / `🟣 tranché, codé plus tard` / `🔴 ouvert`.

---

## A. Identité

- [x] 🟢 **A1. Nom** — **Juv**. (Juvix existe mais nom court, domaine
  différent ; on garde — si conflit : `juv-lang`.)
- [x] 🟢 **A2. Licence** — **Apache-2.0** (protection brevets). `LICENSE` posé.
- [x] 🟢 **A3. Extension** — **`.juv`**.
- [x] 🟢 **A4. Signature syntaxique** — **`seq:`** est le gimmick de Juv :
  l'inversion historique du parallélisme (tout est libre, `seq` ordonne).
- [x] 🟣 **A5. Public premier** — devs Python qui veulent de la perf sans
  réapprendre. Conséquence : stdlib data/nombre d'abord (M4+).

## B. Syntaxe

- [x] 🟢 **B1. Proximité Python** — famille (pas copie exacte).
- [x] 🟢 **B2. Blocs** — indentation significative. Fait.
- [x] 🟢 **B3. Causalité** — automatique partout + `seq:` explicite. **Codé.**
- [x] 🟢 **B4. Types** — `x: int` optionnel, lu mais non vérifié (M4).
- [x] 🟢 **B5. Mutabilité** — immuable par défaut, `mut` explicite. Fait.
- [x] 🟢 **B6. Erreurs** — v1 : erreurs runtime typées (EvalError avec ligne).
  Cible M6 : erreurs comme arêtes causales du graphe.
- [x] 🟣 **B7. Contrats** — `requires/ensures` prévu syntaxiquement (M6).
- [x] 🟢 **B8. Imports** — 1 fichier = 1 module. **`import "f.juv" [as n]`
  codé** : pré-passe (fichiers abaissés dans le MÊME graphe → dédup
  cross-fichiers), `mod.f()`, `mod.CONST`, top-level run 1×, cycles OK,
  portée lexicale des fns de module. Étranger : `foreign c: ...` (M5+).
- [x] 🟢 **B9. Strings** — UTF-8, **`f"..."` interpolation codée**.
- [x] 🟢 **B10. Types de base** — int(i64), float(f64), bool, str, list,
  none, fn. Tensor = M8.
- [x] 🟢 **B11. none** — oui, `none` + `T?` prévu ; jamais de null pointer.
- [x] 🟢 **B12. Appels** — `f(x)` ; **multi-lignes dans ()[]{} codé** ;
  trailing commas OK.

## C. Sémantique

- [x] 🟢 **C1. Valeurs** — par valeur ; listes partageables `Arc<Mutex>`.
- [x] 🟢 **C2. Effets** — v1 : statements = séquentiels ; `print` = effet.
- [x] 🟢 **C3. Déterminisme** — garanti : stress test ×20 runs identiques.
- [x] 🟣 **C4. État mutable** — `mut` dans scope + `xs[i]=`; zone `state{}` = M6.
- [x] 🟢 **C5. Boucles** — `for` (listes + strings), `while`. Fait.
- [x] 🟢 **C6. Récursion** — native ; TCO plus tard.
- [x] 🟢 **C7. I/O** — print/read séquencés par structure de bloc.
- [x] 🟣 **C8. Cristallisation** — déclencheur hybride (`@static` ou seuil
  de traces) ; traces dans le GSP persistant (M4).
- [x] 🟣 **C9. Graduation** — valeur inconnue sur type cristal → déopt vers
  gazeux + re-cristallisation (M4).

## D. GSP

- [x] 🟢 **D1. Représentation** — **DAG hash-consé** (fait) → e-classes en M3.
- [x] 🟣 **D2. Persistance** — choix : SQLite (M2).
- [x] 🟢 **D3. Granularité** — tout : exprs, stmts, fns, module. Traces M4.
- [x] 🟢 **D4. Content-addressed** — oui, NodeKind hash → NodeId. **Fait.**
- [x] 🟢 **D5. Règles de réécriture** — M3-v0 codé : `optimize(g)` =
  pliage constant (arithmétique, concat, comparaisons, négation) +
  code mort (`if false`, `while false`, `for []`, `elif true` → else).
  Règles sûres uniquement (opérandes littéraux — Juv est dynamique).
  `juv opt`/`--opt`. Langage de règles déclaratif = M3+.
- [x] 🟢 **D6. Budget saturation** — codé : MAX_CLASS (fusion refusée
  au-delà), MAX_ITERS (point fixe borné), MAX_SIG_DEPTH (récursion
  `-(-x)` bornée — test chaîne 500 sans débordement). `ufind.rs` scindé.

## E. Exécution

- [x] 🟢 **E1. Backend v1** — interpréteur sur le GSP. **Fait.**
- [x] 🟢 **E2. Ensuite** — codegen C livré v0 (`juv_cgen` : sous-ensemble
  int monomorphe → C via cc/gcc/clang → .dll, FFI usize-sécurisé,
  `--crystal` compile + exécute natif, ~150× sur fib). VM bytecode =
  plus tard.
- [x] 🟢 **E3. Ordonnanceur** — opportuniste : slot budget + branches
  "heavy" (contiennent un Call) uniquement. **Fait + mesuré ×2.9.**
- [x] 🟢 **E4. Partage mutable** — listes `Arc<Mutex>`, `xs[i]=` OK ;
  cellules causales = M5.
- [x] 🟢 **E5. Debug** — `juv graph` dump + REPL `graph`. Trace causale = M5.

## F. Toolchain

- [x] 🟢 **F1. Repo** — git init ✔, workspace cargo 5 crates, docs/,
  examples/, tests/golden/.
- [x] 🟢 **F2. Rust** — 1.100.1 stable-gnu installé.
- [x] 🟢 **F3. Parseur** — hand-written recursive descent. Fait.
- [x] 🟢 **F4. CLI** — `juv run [--seq|--par=N]`, `graph`, `lex`, `test`, `repl`.
- [x] 🟢 **F5. Tests** — unitaires par crate + golden e2e + 7 stress.
- [x] 🟣 **F6. Editor** — coloration syntaxe : plus tard, pas bloquant.

## G. Objectif M1 — ✅ FAIT

- [x] 🟢 fib interprété, parallélisme auto **mesuré ×2.9**, `juv graph`.
- [x] 🟢 REPL : graphe cumulatif, état persistant, commande `graph`.
- [x] 🟢 Bonus livrés : index `l[i]`, `l[i]=v`, f-strings, multi-lignes,
  `#` dans strings, `pop`, for sur strings, `--seq/--par`, `juv test`.

## H. Tranché pour la suite

- [x] 🟢 H1. Mémoire : `Arc<Mutex>` Rust (RAII) ; GC régionalisé = M6.
- [x] 🟢 H2. `int` = i64 wrapping ; bignum = M8.
- [x] 🟢 H3. strings : chars (Unicode scalar), pas graphemes.
- [x] 🟢 H4. Premier pont C livré via codegen (E2) ; TMAD = M5.
- [x] 🟢 H5. binaire `juv` ✔.
- [x] 🟣 H6. README + docs fait ; site/gouvernance = post-V1.

## I. Ordre d'attaque — ✅ EXÉCUTÉ

1..7 faits + benchmark `--seq`/`--par` livré (le "dashboard Juv sur Juv-870"
naissant : seq 2.35s / par 0.82s sur fib27).

## Jalons suivants (priorité)

- [x] 🟢 **M2 — modules** — `import "f.juv" [as n]` + `mod.f()`/`mod.X` :
  pré-passe partage le graphe, top-level exécuté une fois, imports
  imbriqués + cycles (module partiel), portée lexicale des fns.
- [x] 🟢 **M2 — méthodes** — `xs.push(4)`, `"s".upper()` : dispatch à
  l'exécution (module → membre ; sinon desucre `name(obj, args)`).
- [x] 🟢 **M2** — persistance GSP : **JUVG2 binaire maison** (`persist/bin*.rs`
  — varint LEB128, magic-sniffing, `.gspdb` ; `juv trace --text` écrit
  JUVG1 pour le debug, `--crystal` lit les deux). SQLite écarté :
  zéro-dépendance externe (pas de rusqlite possible)
- [x] 🟢 **M2** — pool de threads réutilisable (`pool.rs`, global
  `OnceLock`, workers dormants sur canal) remplace `thread::scope` ;
  saturation → fallback inline (anti-deadlock jobs imbriqués) ;
  `catch_unwind` garantit le join ; fib(25) : 3.4s → 1.3s
- [x] 🟢 **M3-v0** — réécriture GSP : pliage constant + code mort
  (`optimize`, `juv opt`, `run --opt`) — 13 tests
- [x] 🟢 **M3-v0** — e-classes : union-find + fermeture de congruence
  (`a==b ≡ b==a`, `a<b ≡ b>a`, `-(-x) ≡ x`, congruence remonte les
  contextes) — extraction canonique dans `optimize` ; symétrie restreinte
  aux opérandes purs (typage dynamique + effets de bord)
- [x] 🟢 **M4-v0** — traces : `juv trace` enregistre les signatures
  observées par fn (opt-in, zéro coût inactif) ; monomorphe =
  candidate à la cristallisation
- [x] 🟢 **C9** — garanties graduées : `juv trace` écrit `.juvtraces`,
  `juv run --crystal` le charge et erre si une fn monomorphe reçoit
  une signature inconnue (cristal brisé)
- [x] 🟢 **M4-v0** — traces persistées DANS le GSP (records `TRC|fn|sig`,
  `juv trace` écrit `f.gspdb` graphe+traces) + cristallisation v0 :
  `--crystal` lit `.gspdb` d'abord, déopt = erreur si signature inconnue
- [x] 🟢 **E2/H4 — codegen C** (crate `juv_cgen`, zéro-dep) : fns `int`
  monomorphes → C propre (`emit*.rs` ≤150l) → cc/gcc/clang → `.dll`
  chargée (`native.rs`, registre Mutex, LoadLibrary). `call_func` :
  natif si fn compilée + args Int, sinon interpréteur (fallback C9 —
  fns non-int/jamais tracées restent gazeuses). Point fixe : fns
  appelant des fns compilées compilent aussi. `/` exclu (int→float),
  `//` via `juv_fdiv`, `%` = rem C. fib(25)×20 : 103s → 0.69s ≈ ×150

## Livré post-M1 (salves récentes)

- 🟢 **POO** : `class C(B):`, `self`, `init`, attributs classe/instance,
  méthodes liées + non liées (`A.m(self, x)` = super-idiome),
  `isinstance`, `type`, dunder `str`
- 🟢 **try/except/finally + raise**, `for/while...else`, `return` nu
- 🟢 **Exceptions typées** : `raise MonErr("x")`, clauses multiples
  `except Classe [as e]:` (isinstance + héritage), `except:` nu,
  `except e:` = binding catch-all (compat), finally toujours exécuté
- 🟢 **Params par défaut** `def f(a, b=10)`, **kwargs** `f(x=1)`,
  `f(*l)` éclaté, `def f(*rest)`
- 🟢 **Décorateurs** `@d` sur def/class (fabrique `@mk(a)` incluse)
- 🟢 **`match`/`case`** — littéraux, captures, joker `_`,
  déstructuration de listes (récursif), gardes `if`,
  alternatives `case 1, 2:`, erreur "non exhaustif"
- 🟢 **Fermetures réelles** : `def` imbriqué capture l'env de
  définition (BoundFn — chaque exécution = fermeture distincte)
- 🟢 **`global`/`nonlocal`-style** : `global x` écrit au scope module
- 🟢 **`with expr [as n]:`** — protocole `enter()`/`exit(err)` ;
  exit truthy = étouffe l'erreur
- 🟢 **`def f(**kw)`** + `f(**d)` — kwargs restants en dict
- 🟢 **`getattr`/`setattr`/`hasattr`** — introspection d'objets
- 🟢 **Générateurs eager** `yield` → liste de retour
- 🟢 **`expr?`** — propagation de `none` (retour anticipé)
- 🟢 **Sets** `{1, 2}` + compréhension + algèbre (union/inter/diff)
- 🟢 **I/O** : read_file/write_file/append_file/read_lines/exists/
  env_var/sys_args/eprint + `juv run f.juv -- args`
- 🟢 **Temps** : now/clock/sleep ; **nums** : ord/chr/hex/bin/oct/
  round/floor/ceil/divmod/sqrt/sign
- 🟢 **Compréhensions** list/dict/set, ternaire, `in`/`not in`/`is`,
  slices `l[a:b:c]`, `**` `//`, `+=`…, unpacking `a, b = v`,
  multi-assign, comparaisons chaînées, `assert c, msg`, `del l[i]`
- 🟢 **Lambdas + map/filter/reduce/sorted(key)** ; `from "f" import n`
