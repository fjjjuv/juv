# Juv architecture — overview

**Vision**: a universal language and meta-language — syntax as
simple as Python, a far more powerful engine (GSP, causal
parallelism, multi-level AOT/JIT/LLVM compilation, tensor IR), and
**interoperable with every language** through a layered
universal-ABI architecture (see `03-interop.md`).

```
file.juv ──► juv_syntax ──► AST ──► juv_gsp ──► GSP ──► juv_eval ──► output
             (lexer+parser)        (lowering)        (causal eval)
                                                    ▲
                                              juv_rt (builtins, RtValue)
```

Engine outputs: interpretation (default) → **native C code**
(`juv_cgen`, ≈×150 measured) → roadmap: JIT/LLVM, tensors/polyhedra,
foreign front-ends (X1: foreign code lowered into the same GSP).

## Foundational decisions

1. **The GSP is hash-consed**: each unique sub-expression exists
   only once. Content-addressing → the base of future incremental
   compilation.
2. **Immutability by default** makes causal execution safe: two
   causally unrelated sub-expressions can run in parallel with no
   possible data race.
3. **RtValue lives in juv_rt**, not in the evaluator: a clean
   boundary toward the future TMAD (self-describing memory fabric).
4. **Parallelism is a budget, not a decision**: `PAR_BUDGET`
   (≈2×cores) bounds in-flight tasks; on 1 core everything is
   sequential.
5. **`seq` is the only explicit ordering control** — the inverse of
   every other language (them: sequential by default + explicit
   `par`; us: parallel by default + explicit `seq` when order
   matters).

## The 150-line rule

No source file exceeds ~150 lines. A module that grows splits into
a sub-folder (`lexer/` → cursor + scan + words; `parser/` → expr +
atom + stmt). This forces crisp responsibility boundaries and makes
review/debugging easier.

## Crate map

| Crate | Input | Output | Must NEVER depend on |
|---|---|---|---|
| juv_syntax | text | AST | gsp, eval |
| juv_gsp | AST | deduplicated graph | eval |
| juv_rt | — | RtValue + builtins | syntax, gsp, eval |
| juv_eval | GSP | execution | syntax (via gsp only for op-codes) |
| juv_cli | args | exit code | — |

## Known M1 limits (accepted)

- Multi-line calls unsupported (1 statement = 1 line).
- `#` inside a string = comment cut (planned fix: quote-aware scanner).
- `x: int` read but not checked (crystallisation = M4).
- No `l[i]` indexing, no `l.append` method — `push(l, x)` builtin.
