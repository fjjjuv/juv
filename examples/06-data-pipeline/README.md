# 06 — Data pipeline (ETL)

[Français](README_FR.md) · **English**

`pipeline.juv` — a complete extract-transform-load job: read CSV
sales data, aggregate revenue per product and per month, write a
text report plus a summary CSV.

```sh
cd examples/06-data-pipeline
juv run pipeline.juv
# → dist/rapport.txt + dist/par_mois.csv
```

Structure:

```
donnees/ventes.csv   → input (date,produit,quantite,prix_unitaire)
pipeline.juv         → the ETL (~40 lines)
dist/                → generated artifacts
```

What it shows:

- `csv_read` / `csv_write` — real CSV in and out
- dicts as aggregate accumulators (`x if in else` pattern)
- `for k, v in d.items()`, `float()`, `str()`
- `mkdir`, `write_file`, `join` — emitting artifacts

Dependencies: none — the CSV ships with the project.
