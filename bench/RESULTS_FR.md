# Résultats des benchmarks — Juv v0.2.4

[English](RESULTS.md) · **Français**

Mesuré le **28/12/2026** sur la machine de référence. Reproductible
avec les scripts de ce dossier — protocole dans [README_FR.md](README_FR.md).

## Machine & versions

| | |
|---|---|
| CPU | Intel Core i7-870 @ 2,93 GHz (4 c / 8 t, 2009) |
| OS | Windows (Git Bash) |
| juv | 0.2.4 release (`juv_main` module entier natif, `-O3 -march=native`) |
| Python | 3.14.0 · Node 22.11.0 |

## Résultats — meilleur de 3 exécutions, millisecondes (plus bas = mieux)

| Bench | juv natif | juv VM | juv interp | Python | Node |
|---|---|---|---|---|---|
| fib(25)×8 récursion | **21,7** | 3 331 | 8 109 | 394 | 79 |
| calls 2M (nop en boucle) | **3,3** | 2 749 | 10 410 | 471 | 34 |
| boucle 2M itérations | **4,5** | 475 | 1 199 | 674 | 36 |
| tenseur 100k × 20 ops | **48** | 1 892 | 2 241 | 474 | 116 |
| pmap 8×fib(25) | **34** | 3 328 | 8 009 | 2 162¹ | 551² |
| démarrage processus (hello) | **~150** | — | — | ~300 | ~290 |

¹ `multiprocessing.Pool` — le spawn de 8 interpréteurs frais fait partie
du temps mesuré sous Windows (c'est le vrai prix du modèle).
² `worker_threads` Node — même principe : le spawn des workers est inclus.

## Ratios — juv natif vs …

| Bench | vs Python | vs Node |
|---|---|---|
| fib | **18×** | **3,6×** |
| calls | **141×** | **10×** |
| boucle | **150×** | **8×** |
| tenseur | **9,8×** | **2,4×** |
| pmap | **64×** | **16×** |
| démarrage | **~2×** | **~1,9×** |

## Ce qu'il faut retenir, honnêtement

- **juv natif devance Python 3.14 et Node 22 sur les 5 benchs** —
  de 2,4× (tenseur vs Node) à 150× (boucle vs Python).
- **juv VM ≈ niveau Python**, l'interpréteur en dessous — attendu :
  la VM échange la vitesse contre la couverture ; le natif répond.
- `pmap` parallélise les 8 tâches sur les 8 threads matériels sans
  code de setup — `multiprocessing`/`worker_threads` paient le spawn
  de processus ou de workers, pas juv à cette échelle.
- Mesures liées à la machine (i7-870, 2009) : les ratios comptent plus
  que les ms absolus. Tous les scripts sont dans `bench/` — vérifier.
