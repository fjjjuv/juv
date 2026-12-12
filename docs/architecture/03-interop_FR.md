# Interop universelle — architecture par couches d'ABI

Objectif : **tout langage appelable depuis Juv, tout code Juv capable
d'orchestrer tout autre code** — sans connecteur ad-hoc par langage,
mais en s'appuyant sur les protocoles/ABI universels qui couvrent déjà
des familles entières de langages. C'est le chemin d'ingénierie vers
les inventions du cahier : **I-3 TMAD** (couche 3), **I-4 PPS**
(appels par capacité sémantique — la couche contrôle ultime) et
**X1** (code étranger abaissé dans le GSP).

```
surface unique :  foreign "lang:mod": f(x) -> ty
                  import "lang:mod"  (à venir)
        │
   ┌────▼────────────────────────────────────────────────┐
   │  dispatch par préfixe : C-ABI | worker | wasm | tmad │
   └────┬──────────┬──────────┬──────────┬────────────────┘
        │          │          │          │
   libs natives  process   sandbox   tissu mémoire
   (.so/.dll)   vivant     Wasm      zéro-copie TMAD
               (worker)                        ▲
                                    même buffer lu par
                                    tous les runtimes
```

## Couche 1 — ABI C / bibliothèques natives *(livré)*

`foreign "lib.dll": f(a, b) -> int` → `LoadLibrary`/`dlopen` +
`GetProcAddress`/`dlsym`, marshalling Juv→i64 (`int`, `bool`,
`float`=bits, `str`=`char*`, `list<T>`=buffer `[err|len|cap|data]`).
Couvre : C, C++, Rust, Zig, Go(-cshared), Fortran, Nim, D, Swift,
.NET natif… — tout langage qui exporte en C ABI.
Fichiers : `juv_cgen/native.rs`, `sysdl.rs`, `juv_eval/foreign.rs`.

## Couche 2 — Workers runtimes dynamiques *(livré)*

Un process `python -u` / `node` **vivant** par session, protocole
lignes-JSON stdin/stdout. `foreign "python:math": sqrt(x) -> float`.
Le résultat non-sérialisable devient un **objet distant**
(`Dict{__fobj,__foid}`) : `h.m(a)`, `h[k]`, `h[k]=v`, `h.attr`,
`h(args)` (`__call__`) et kwargs s'exécutent dans le runtime étranger.
Couvre aujourd'hui : Python (pip), Node.js (npm, `node:` natifs).
Fichiers : `juv_eval/worker.rs`, `pyworker.rs`, `jsworker.rs`, `fobj.rs`.

## Couche 3 — Tissu mémoire canonique zéro-copie *(v0 livré, T1)*

TMAD : format auto-descriptif (magic, dtype, dims, données contiguës
— `docs/tmad/SPEC.md`), layout visé **compatible Apache Arrow**.
v0 = fichiers (`buf_write`/`buf_read`, lecteurs `tmad.h`/`tmad.py`).
Jalon **T1** : `mmap` / mémoire partagée nommée / IPC — un module
compilé Juv, un worker Python et une lib C lisent **le même buffer
sans sérialisation ni copie**. C'est la couche qui rend l'interop
universelle *rapide* : les données voyagent par référence.

## Couche 4 — WebAssembly / Component Model *(T2)*

`foreign "wasm:mod.wasm": f(a) -> ty` — sandbox portable. Couvre
tout langage compilant vers Wasm : Rust, C/C++, Go, C#, Kotlin,
AssemblyScript… Host maison (zéro-dep), bindings mémoire via TMAD.

## Couche 5 — VMs, runtimes managés, GPU *(T3, T4)*

Généralisation du patron worker (couche 2), puis liaisons natives :
- **JVM** (Java, Kotlin, Scala, Clojure) : JNI / Panama FFM.
- **.NET** (C#, F#) : hosting CLR natif ou couche 1 (NativeAOT).
- **BEAM** (Erlang/Elixir) : ports/NIFs.
- **Lua, Ruby, PHP, R, Julia** : C-API d'embarquement ou workers.
- **GPU/matériel** (T4) : CUDA, Vulkan/SPIR-V, Metal, LLVM — tenseurs
  (M8) transportés zéro-copie via couche 3.

## Le cap : X1 — code étranger abaissé dans le GSP

L'horizon le plus profond : au lieu d'appeler le runtime étranger,
**ingérer son code** — front-end Python-subset → nœuds GSP → même
cristallisation → même codegen C. Approche Truffle/Graal : un moteur,
plusieurs front-ends ; une fonction Python-ingérée devient native Juv.
Périmètre honnête : sous-ensemble du langage source (pas `eval`,
`exec`, monkey-patching). Recherche, pas promesse.

## Principe directeur

> Les **données** voyagent zéro-copie (couche 3), le **contrôle**
> voyage par appels (couches 1-2-4-5), et la **syntaxe** reste une
> seule ligne `foreign`/`import` quel que soit le runtime dessous.
