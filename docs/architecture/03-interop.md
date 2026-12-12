# Universal interop — layered ABI architecture

Goal: **every language callable from Juv, all Juv code able to
orchestrate any other code** — with no per-language ad-hoc
connector, but built on the universal protocols/ABIs that already
cover whole language families. This is the engineering path toward
the spec's inventions: **I-3 TMAD** (layer 3), **I-4 PPS**
(calls by semantic capability — the ultimate control layer) and
**X1** (foreign code lowered into the GSP).

```
single surface :  foreign "lang:mod": f(x) -> ty
                  import "lang:mod"  (coming)
        │
   ┌────▼────────────────────────────────────────────────┐
   │  dispatch by prefix : C-ABI | worker | wasm | tmad   │
   └────┬──────────┬──────────┬──────────┬────────────────┘
        │          │          │          │
   native libs  living    sandbox    memory fabric
   (.so/.dll)   process   Wasm       zero-copy TMAD
               (worker)                       ▲
                                    the same buffer read
                                    by every runtime
```

## Layer 1 — C ABI / native libraries *(delivered)*

`foreign "lib.dll": f(a, b) -> int` → `LoadLibrary`/`dlopen` +
`GetProcAddress`/`dlsym`, Juv→i64 marshalling (`int`, `bool`,
`float`=bits, `str`=`char*`, `list<T>`=buffer `[err|len|cap|data]`).
Covers: C, C++, Rust, Zig, Go(-cshared), Fortran, Nim, D, Swift,
native .NET… — any language that exports through the C ABI.
Files: `juv_cgen/native.rs`, `sysdl.rs`, `juv_eval/foreign.rs`.

## Layer 2 — Dynamic-runtime workers *(delivered)*

A **living** `python -u` / `node` process per session, JSON-lines
protocol over stdin/stdout. `foreign "python:math": sqrt(x) -> float`.
A non-serialisable result becomes a **remote object**
(`Dict{__fobj,__foid}`): `h.m(a)`, `h[k]`, `h[k]=v`, `h.attr`,
`h(args)` (`__call__`) and kwargs execute inside the foreign runtime.
Covers today: Python (pip), Node.js (npm, `node:` natives).
Files: `juv_eval/worker.rs`, `pyworker.rs`, `jsworker.rs`, `fobj.rs`.

## Layer 3 — Canonical zero-copy memory fabric *(v0 delivered, T1)*

TMAD: self-describing format (magic, dtype, dims, contiguous data
— `docs/tmad/SPEC.md`), target layout **Apache Arrow compatible**.
v0 = files (`buf_write`/`buf_read`, `tmad.h`/`tmad.py` readers).
**T1** milestone: `mmap` / named shared memory / IPC — a compiled
Juv module, a Python worker and a C lib read **the same buffer
with no serialisation and no copy**. This is the layer that makes
universal interop *fast*: data travels by reference.

## Layer 4 — WebAssembly / Component Model *(T2)*

`foreign "wasm:mod.wasm": f(a) -> ty` — portable sandbox. Covers
every language compiling to Wasm: Rust, C/C++, Go, C#, Kotlin,
AssemblyScript… Home-grown host (zero-dep), memory bindings via TMAD.

## Layer 5 — VMs, managed runtimes, GPU *(T3, T4)*

Generalisation of the worker pattern (layer 2), then native links:
- **JVM** (Java, Kotlin, Scala, Clojure): JNI / Panama FFM.
- **.NET** (C#, F#): native CLR hosting or layer 1 (NativeAOT).
- **BEAM** (Erlang/Elixir): ports/NIFs.
- **Lua, Ruby, PHP, R, Julia**: embedding C-API or workers.
- **GPU/hardware** (T4): CUDA, Vulkan/SPIR-V, Metal, LLVM — tensors
  (M8) carried zero-copy via layer 3.

## The deep horizon: X1 — foreign code lowered into the GSP

The deepest horizon: instead of calling the foreign runtime,
**ingest its code** — Python-subset front-end → GSP nodes → same
crystallisation → same C codegen. Truffle/Graal approach: one
engine, several front-ends; an ingested Python function becomes
native Juv. Honest scope: a subset of the source language (no
`eval`, `exec`, monkey-patching). Research, not a promise.

## Guiding principle

> **Data** travels zero-copy (layer 3), **control** travels by
> calls (layers 1-2-4-5), and **syntax** stays a single
> `foreign`/`import` line whatever the runtime underneath.
