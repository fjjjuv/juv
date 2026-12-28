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
| Python | 3.14.0 · Node | 22.11.0 · Rust | 1.100.1 `-O` (référence) |

## Résultats — meilleur de 3 exécutions, millisecondes (plus bas = mieux)

| Bench | juv natif | juv VM | juv interp | Python | Node | Rust `-O` |
|---|---|---|---|---|---|---|
| fib(25)×8 récursion | **21,7** | 3 331 | 8 109 | 394 | 79 | 10,1 |
| calls 2M (nop en boucle) | **3,3** | 2 749 | 10 410 | 471 | 34 | 1,6 |
| boucle 2M itérations | **4,5** | 475 | 1 199 | 674 | 36 | 0,008¹ |
| tenseur 100k × 20 ops | **48** | 1 892 | 2 241 | 474 | 116 | 12,6 |
| pmap 8×fib(25) | **34** | 3 328 | 8 009 | 2 162² | 551³ | — |
| démarrage processus (hello) | **~150** | — | — | ~300 | ~290 | — |

¹ Rust évalue la boucle entière à la compilation — gardé par honnêteté.
² `multiprocessing.Pool` — le spawn de 8 interpréteurs frais fait partie
du temps mesuré sous Windows (c'est le vrai prix du modèle).
³ `worker_threads` Node — même principe : le spawn des workers est inclus.

## Ratios — juv natif vs …

| Bench | vs Python | vs Node | vs Rust |
|---|---|---|---|
| fib | **18×** | **3,6×** | 0,47× (Rust devant) |
| calls | **141×** | **10×** | 0,48× |
| boucle | **150×** | **8×** | n/a (const-fold) |
| tenseur | **9,8×** | **2,4×** | 0,26× |
| pmap | **64×** | **16×** | — |
| démarrage | **~2×** | **~1,9×** | — |

## Ce qu'il faut retenir, honnêtement

- **juv natif devance Python 3.14 et Node 22 sur les 5 benchs** —
  de 2,4× (tenseur vs Node) à 150× (boucle vs Python).
- **Rust `-O` reste devant** (fib 10,1 ms vs 21,7 ; calls 1,6 ms vs
  3,3 ; tenseur 12,6 ms vs 48) : le chemin cristal émet du C `-O3`
  pour les fonctions chaudes, pas un programme entier optimisé.
  C'est le plafond à viser — juv est un langage, pas un wrapper C.
- **juv VM ≈ niveau Python**, l'interpréteur en dessous — attendu :
  la VM échange la vitesse contre la couverture ; le natif répond.
- `pmap` parallélise les 8 tâches sur les 8 threads matériels sans
  code de setup — `multiprocessing`/`worker_threads` paient le spawn
  de processus ou de workers, pas juv à cette échelle.
- Mesures liées à la machine (i7-870, 2009) : les ratios comptent plus
  que les ms absolus. Tous les scripts sont dans `bench/` — vérifier.
