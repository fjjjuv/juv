# TMAD v0 — Tissu Mémoire Auto-Descriptif

Format binaire minimal pour échanger des tableaux numériques entre
Juv, C et Python **sans sérialisation coûteuse** : un en-tête fixe,
les dimensions, puis les données contiguës en mémoire.

Aujourd'hui il circule par **fichier** (`buf_write`/`buf_read`).
Plus tard il vivra en mémoire partagée : le codegen C produira des
buffers que Python lira sans copie (zéro-copie réelle).

## Layout octet par octet

| Offset | Champ | Taille | Valeur |
|---|---|---|---|
| 0 | magic | 5 | `TMAD1` (ASCII) |
| 5 | dtype | 1 | `1` = i64 · `2` = f64 |
| 6 | ndims | 1 | nombre de dims (1..=8) |
| 7 | réservé | 1 | `0` — futur (flags, endianness) |
| 8 | dims | 8 × ndims | u64 little-endian chacune |
| 8+8·n | données | 8 × ∏dims | éléments little-endian contigus |

- Toutes les données sont **little-endian**, éléments de 8 octets.
- `v0` écrit toujours `ndims = 1` (list Juv plate) ; le lecteur doit
  supporter n dims quelconques (produit des dims = n° d'éléments).
- Taille totale = `8 + 8·ndims + 8·∏dims`.

## Erreurs à rejeter

- Magic absent ou ≠ `TMAD1`
- dtype inconnu
- `ndims` hors `1..=8` ou en-tête tronqué
- données plus courtes que `∏dims × 8` (buffer tronqué)

## Lecteurs de référence

- **C** : `tmad.h` — `tmad_read(path, &hdr) -> *data` (header-only,
  un `malloc` unique header+data, vérifs complètes).
- **Python** : `tmad.py` — `read(path) -> (dtype, dims, list[int|float])`
  (stdlib `struct` uniquement).
- **Juv** : `buf_write(path, list)`, `buf_read(path) -> list`,
  `buf_info(path) -> "TMAD1 i64[5]"` (builtins `juv_rt::buffns`).

## Exemple

```juv
buf_write("v.tmad", [10, 20, 30])
print(buf_info("v.tmad"))     # TMAD1 i64[3]
print(buf_read("v.tmad"))     # [10, 20, 30]
```

```python
import tmad
dt, dims, vals = tmad.read("v.tmad")  # ("i64", (3,), [10, 20, 30])
```
