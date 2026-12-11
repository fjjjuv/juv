# 06 — Pipeline de données (ETL)

**Français** · [English](README.md)

`pipeline.juv` — un extract-transform-load complet : lire un CSV
de ventes, agréger le CA par produit et par mois, écrire un
rapport texte plus un CSV de synthèse.

```sh
cd examples/06-data-pipeline
juv run pipeline.juv
# → dist/rapport.txt + dist/par_mois.csv
```

Structure :

```
donnees/ventes.csv   → l'entrée (date,produit,quantite,prix_unitaire)
pipeline.juv         → l'ETL (~40 lignes)
dist/                → les artefacts générés
```

Ce que ça montre :

- `csv_read` / `csv_write` — du vrai CSV en entrée et en sortie
- les dicts comme accumulateurs (`x if in else`)
- `for k, v in d.items()`, `float()`, `str()`
- `mkdir`, `write_file`, `join` — émettre des artefacts

Dépendances : aucune — le CSV est fourni avec le projet.
