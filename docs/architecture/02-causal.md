# Causal execution — how parallelism emerges

## Rule

In `f(a) + g(b)`: lhs and rhs share no mutable data (everything is
immutable by default) → they are **causally independent** →
`eval_binary` tries to grab a slot in `PAR_BUDGET`; if granted, rhs
runs on a `std::thread::scope`.

```
fib(n-1) + fib(n-2)
   │          │
   └─ independent ─┘  → 2 threads if budget available
        join → apply_binop
```

## Budget

`PAR_BUDGET = 2 × cores` (i7-870 → 8 slots). Exhausted → sequential.
It's a primitive work-stealing scheme: the top of the recursive
tree parallelises, the bottom stays sequential (exactly the right
trade-off: spawn overhead is only paid where the work is large).

## Why it's safe

- Immutability by default → no possible data race between branches.
- Shared `Env` = `Arc<Mutex<HashMap>>` → Sync, locked reads.
- Effects (`print`, assign) live at the *statement* level, sequential.
- `and`/`or` short-circuits stay sequential (real causal dependency).

## Non-determinism

Execution order varies, **the result doesn't**: stress test 1 runs
fib(18) ×20 and demands 20× the same result.

## Accepted M1 limits

- Thread-per-spawn (no reusable pool) — ~50µs/spawn overhead,
  acceptable since budget is small and branches are large.
- `mut` in a scope captured by a parallel expression: to be hardened
  in M5 (refuse parallelism if the branch reads a mut cell).
