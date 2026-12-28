# API — Juv builtins (reference)

Surface of native functions, by domain. All resolve without an
import; runtime errors are in English (French via `juv lang fr`).
`p` = raw pointer (`Int` — i64 ABI, usable as-is by `foreign`).

## Core

| Builtin | Role |
|---|---|
| `print(…)`, `input()` | console I/O |
| `len(x)`, `range(n)`, `enumerate(l)`, `zip(a,b)`, `sorted(x)` | iteration (`sorted` also sets/dicts/strings) |
| `str/int/float/type(x)`, `list(x)`, `set(x)` | conversion + introspection |
| `push/pop/get/del/at/has/keys/values/items` | lists & dicts |
| `append/insert/remove/extend/sort/count`, `pop(l[,i])` `pop(d,k[,def])` | Python-style list methods |
| `clear(c)`, `copy(c)` | empty in place / shallow copy (list/dict/set; scalar → identity) |
| `sum/min/max/abs`, `reverse`, `join(l, sep)` | aggregation (`xs.reverse()` mutates in place) |
| `map/filter/reduce/any/all` | HOF |
| `upper/lower/split/strip/lstrip/rstrip/replace` | strings |
| `startswith/endswith/find/count` | string search (`find` → index or -1) |
| `round(x[,n])`, `floor/ceil` | rounding — 2nd arg = decimals |
| `wadd/wsub/wmul` | **wrapping** i64 arith (LCG/PRNG/hash constants) |
| `sin cos tan asin acos atan atan2 exp expm1 log log2 log10 log1p hypot cbrt pow` | math on floats |
| `ord/chr/hex/bin/oct`, `band bor bxor bnot shl shr ushr` | int/char + bitwise ops |
| `isinstance(x, t)` | user classes **and** builtin names `int str float list dict set bool fn module class object` (or a list of them) |
| `getattr/setattr/hasattr` | object fields — `hasattr(v,"m")` on builtin values tests the `v.m()` sugar |
| `super()`, `staticmethod` | base-class view (methods) + no-`self` decorator |
| `now/clock`, `sleep(n)` — n = int **seconds** (floats refused), `cwd()`, `exit([code])`, `env_var(k[,def])` | time + process |
| `add/discard/union/inter/diff` | sets |
| `buf_write/buf_read/buf_info` | raw buffers |
| `refondre(f)` | trace + native crystal (M4) |
| `capable(cap, n, specs)` | PPS — call by capability (I-4) |

## JS shim (`j*`) — X1

`jget/jdel/jset/jadd/jtypeof` (agnostic `o.k` access),
`jstype/jnum/jparse/jstr/jint/jpint/jradix/jfixed`,
`jseq/jsplice/jfill/jlindex/jmath/jrest/jrep1/jshift/junshift/jtype`,
home-grown regex `jre_new/jre_test/jre_exec/jre_all/jmatch/jmatchall/
jsearch/jreplace/jreplaceall/jsplit`, generators `jgen/jnext/
jvalues`, symbols `jsym/jsym_for/jsym_key`, `lget/lset`.

`jsearch(s, re)` is JS `String.search`: `re` is a **regex** (not a
plain substring) → first-match index or −1. `jreplace(s, re, rep)`
and `jreplaceall` share the `(s, re, rep)` argument order.

## Rust shim (`r*`) — X1

`rprintln/rprint/reprintln/reprint/rformat/rassert/rpanic/rdbg/
runwrap/rerr/risok`, `cprintf` (C).

## Zero-copy shm (T1 + M5)

| Builtin | Role |
|---|---|
| `shm_init(name, cells)` | create/attach a named segment |
| `shm_put(name, i, v)` / `shm_get(name, i)` | single i64 **cell** — on a block offset, `shm_get` returns the `[len]` header cell, not the data (use `shm_getlist`/`shm_get_t` for the payload) |
| `shm_put(name, off, xs)` / `shm_getlist(name, off)` | zero-serialisation int-list `[len|data…]` block |
| `shm_put_t(name, off, tensor)` | typed block `['TM'|dtype|ndim|dims|data]` |
| `shm_get_t(name, off)` | reads back the nested list (self-describing) |
| **`shm_tptr(name, off)`** | **raw pointer to the data — `foreign` indexes into the segment, zero copy** |
| **`shm_tinfo(name, off)`** | `[dtype, ndim, dims…]` to bound `p` |
| `shm_refs/free/close` | refcount + release |
| `shm_sweep(name)` | reclaims refs of dead pids |

## Wasm host (T2)

`wasm_read/write(path, off, …)` memory of the cached instance,
`wasm_setg` global, `wasm_imp` import stub. `foreign "f.wasm"`
and `0x0d` components are routed to the home-grown host (MVP +
post-MVP + exceptions + Component Model v0: `with`, instances,
canon lift/lower). Exception handling is **partial**: modules
whose Tag section follows Global are rejected (`Tag section
must appear before Global`) — a stricter ordering than the spec
requires.

## Exact bignum (M8)

`big_add/sub/mul/div/rem/cmp`, `big(p)` conversion, `reshape`,
`bigf*` (exact fractions).

## Tensors + Vulkan GPU (M8/T4)

| Builtin | Role |
|---|---|
| `n_tensor/n_shape/n_get/n_set` | f64/i64 n-dim tensor |
| `n_add/n_mul/n_dot/n_sum` | elementwise + tree reduction (Vulkan SPIR-V / CUDA PTX / Metal MSL / OpenCL f64 where available, CPU fallback) |
| `n_add32/n_mul32/n_sum32` | **opt-in f32** — f32 rounding on both sides (GPU verified GeForce 210) |
| `n_add_async/n_mul_async` | submit + token (Vulkan fence / immediate CPU) |
| `n_await(token)` | wait — token consumed, clean error otherwise |
| `gpu_probe/gpu_device` | available GPU backend (auto: Vulkan→CUDA→Metal→OpenCL) + name |

`JUV_GPU=off` disables all GPU; `JUV_GPU=vulkan|cuda|metal|opencl`
(comma list accepted) allows only those backends — the auto order
is preserved among them. `JUV_GPUDEBUG=1` shows the probe.

## DX task builtins — one call = one chatty task

| Builtin | Role |
|---|---|
| `basename/dirname/extname` | path components |
| `join_path(a, b, …)` | portable path (OS separator) |
| `mkdir/rm/cp/mv` | recursive dirs, copy, cross-fs move |
| `ls(pat)` | dir entries — home-grown `*`/`?` glob |
| `walk(dir[, pat])` | `os.walk` — `[dir, [dirs], [files]]` per level, recursive |
| `is_dir` | dir test |
| `csv_read/csv_write` | CSV (quotes/`""`, opt. delim) → `list<list>` |
| `run_cmd(exe, [args])` | spawn → `{out, err, code}` (no shell) |
| `sh("cmd")` | same via the OS shell (`cmd /C` / `sh -c`) |
| `date()/fmt_time(ts)` | ISO UTC `YYYY-MM-DD HH:MM:SSZ` |
| `read_stdin()` | whole stdin stream → str |
| `pmap(f, xs)`/`pfilter` | map/filter on the M2 pool — **order preserved** |
| `retry(f, n[, delay])` | n attempts; `f` receives the try number, **0-based** (`f(0)` first) |
| `timeout(f, ms)` | cooperative deadline (calls + loops + VM back-edges) — `sleep`/`run_cmd` interrupted (run_cmd killed) |
| `memoize(f)` | cached closure wrapper (`Value::Closure(Memo)`) |
| `http_get/http_post` | → `{code, body}` — `wininet.dll`/`libcurl` dlopen |

## Permissions & wired (M9.3)

`has_permission(n)`/`ask_permission(n)` — per-OS router:
on desktop, free (`stockage`, `reseau`, `notifications`,
`serial`, `usb`) → `true`, gated (`camera`, `micro`, `gps`,
`gps_background`, `bluetooth`) → honest `false`; unknown
permission → named error. On Android the generated
`JuvActivity` requests every declared perm at startup and
writes the granted juv names to `{app}/.juv_perms` — both
builtins read that live state (`ask_permission` re-prompts
mid-app are not wired: it reports the startup answer).

`wired_open(port)` (`"COM3"`→`\\.\COM3`, `/dev/ttyUSB0`) →
int handle; `wired_write(h, s)`, `wired_read(h[, n])`,
`wired_close(h)` — serial/USB through OS files.

Lifecycle: `def on_start()` is called by the launcher before
the module body (`on_pause`/`on_resume`: mobile launchers).

## Packaging (M9)

`juv build windows|linux|macos|android|ios [dir]` — reads
`dir/app.juv` (literal `app {}` block, zero code executed),
scans the multi-language project (collision guards), generates
`AndroidManifest.xml`/`Info.plist`, produces on the host OS a
**self-extracting exe** (`JUVAPP1` tail payload read at startup
→ `.juvapp-<pid>/` extraction → run). Mobile: **complete** gradle
project (`JuvActivity.java`: manifest `requestPermissions`,
lifecycle → Juv hooks, USB OTG `UsbManager`) or generated
`.app`+`AppDelegate.swift` — named abstention without SDK/Xcode.
`juv dev`: `adb` probe + named message.

## Interop

`foreign "lib|py:mod|node:mod|wasm:f|java:C|dotnet:C|ruby:…|php:…"
: f(…) -> ty` — ABI layers: C-ABI, persistent workers,
home-grown wasm host, JVM/.NET/BEAM. Marshalling: int/bool/float/
str/list/struct-ptr; `p` = raw pointer passed through as-is.

`foreign` declares **functions only** — a foreign variable
(`pi -> float`) is refused at parse (`expected LParen`). Read
constants via a getter (`_ -> float`) or inline them in Juv.
