# 04 — API client (backend service)

[Français](README_FR.md) · **English**

`api_fetch.juv` — the "service backend" shape without any
framework: call an HTTP API, bound the wait, retry failures,
parse JSON, degrade cleanly offline.

```sh
juv run examples/04-api-client/api_fetch.juv
```

Online you get live data from `api.github.com`; offline the
`try/except` prints a clear message — no crash, no traceback.

What it shows:

- `http_get(url)` → `{code, body}` (and `http_post` exists)
- `retry(fn, n)` — re-run a raising function n times
- `timeout(fn, ms)` — bound any computation
- `jparse(str)` / `jstr(v)` — JSON both ways
- `raise f"..."` + `try/except e` — real error handling

Dependencies: network access for the live demo; the script itself
is std-only.
