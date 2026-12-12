# TMAD v0 — Self-Describing Memory Fabric

Minimal binary format for exchanging numeric arrays between
Juv, C and Python **without costly serialisation**: a fixed
header, the dimensions, then contiguous data in memory.

Today it travels by **file** (`buf_write`/`buf_read`).
Later it will live in shared memory: the C codegen will emit
buffers that Python reads without copying (real zero-copy).

## Byte-by-byte layout

| Offset | Field | Size | Value |
|---|---|---|---|
| 0 | magic | 5 | `TMAD1` (ASCII) |
| 5 | dtype | 1 | `1` = i64 · `2` = f64 |
| 6 | ndims | 1 | number of dims (1..=8) |
| 7 | reserved | 1 | `0` — future (flags, endianness) |
| 8 | dims | 8 × ndims | u64 little-endian each |
| 8+8·n | data | 8 × ∏dims | contiguous little-endian elements |

- All data is **little-endian**, 8-byte elements.
- `v0` always writes `ndims = 1` (flat Juv list); readers must
  support arbitrary n dims (product of dims = element count).
- Total size = `8 + 8·ndims + 8·∏dims`.

## Errors to reject

- Missing magic or ≠ `TMAD1`
- Unknown dtype
- `ndims` outside `1..=8` or truncated header
- data shorter than `∏dims × 8` (truncated buffer)

## Reference readers

- **C**: `tmad.h` — `tmad_read(path, &hdr) -> *data` (header-only,
  a single header+data `malloc`, full checks).
- **Python**: `tmad.py` — `read(path) -> (dtype, dims, list[int|float])`
  (stdlib `struct` only).
- **Juv**: `buf_write(path, list)`, `buf_read(path) -> list`,
  `buf_info(path) -> "TMAD1 i64[5]"` (builtins `juv_rt::buffns`).

## Example

```juv
buf_write("v.tmad", [10, 20, 30])
print(buf_info("v.tmad"))     # TMAD1 i64[3]
print(buf_read("v.tmad"))     # [10, 20, 30]
```

```python
import tmad
dt, dims, vals = tmad.read("v.tmad")  # ("i64", (3,), [10, 20, 30])
```
