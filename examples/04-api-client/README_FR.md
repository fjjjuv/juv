# 04 — Client API (service backend)

**Français** · [English](README.md)

`api_fetch.juv` — la forme « service backend » sans framework :
appeler une API HTTP, borner l'attente, réessayer les échecs,
parser le JSON, dégrader proprement hors-ligne.

```sh
juv run examples/04-api-client/api_fetch.juv
```

En ligne vous obtenez des données réelles d'`api.github.com` ;
hors-ligne le `try/except` affiche un message clair — pas de
crash, pas de traceback.

Ce que ça montre :

- `http_get(url)` → `{code, body}` (et `http_post` existe)
- `retry(fn, n)` — relance n fois une fonction qui lève
- `timeout(fn, ms)` — borne n'importe quel calcul
- `jparse(str)` / `jstr(v)` — JSON dans les deux sens
- `raise f"..."` + `try/except e` — vraie gestion d'erreur

Dépendances : accès réseau pour la démo en direct ; le script
lui-même n'utilise que la std.
