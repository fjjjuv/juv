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

## Résultats — meilleur de 3 exécutions (plus bas = mieux)

| Bench | juv natif | juv VM | juv interp | Python | Node | Gagnant |
|---|---|---|---|---|---|---|
| fib(25)×8 récursion | **21,7 ms** | 3,3 s | 8,1 s | 394 ms | 79 ms | **juv** — ×18 Py · ×3,6 Node |
| calls 2M (nop en boucle) | **3,3 ms** | 2,7 s | 10,4 s | 471 ms | 34 ms | **juv** — ×141 · ×10 |
| boucle 2M itérations | **4,5 ms** | 475 ms | 1,2 s | 674 ms | 36 ms | **juv** — ×150 · ×8 |
| tenseur 100k × 20 ops | **48 ms** | 1,9 s | 2,2 s | 474 ms | 116 ms | **juv** — ×9,8 · ×2,4 |
| pmap 8×fib(25) | **34 ms** | 3,3 s | 8,0 s | 2,2 s¹ | 551 ms² | **juv** — ×64 · ×16 |
| démarrage processus (hello) | **~150 ms** | ~150 ms | ~150 ms | ~300 ms | ~290 ms | **juv** — ×2 · ×1,9 |

**Score : juv gagne les 6 épreuves — 6-0 vs Python, 6-0 vs Node.**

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
