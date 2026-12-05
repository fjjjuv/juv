# Cahier des charges — Langage JUV
## Version RADICALE — « Inventer, ne pas copier »

**Version :** 0.2 — Doctrine d'invention maximale
**Date :** décembre 2025
**Statut :** Dossier de rupture technologique

---

## 0. Doctrine du projet

> Règle n°1 : **aucun composant existant n'est adopté tel quel s'il peut être
> repensé.** LLVM, WASM, MLIR, les GC, les systèmes de types classiques sont
> étudiés comme *références à dépasser*, pas comme fondations.
> Règle n°2 : chaque brique de Juv doit répondre à la question —
> *« qu'est-ce que personne n'a jamais fait ici, et pourquoi ? »*
> Règle n°3 : les inventions sont hiérarchisées en **3 cercles** :
> - **Cercle A** — faisable aujourd'hui, original dans sa combinaison
> - **Cercle B** — faisable mais inédit (personne ne l'a industrialisé)
> - **Cercle C** — recherche frontière, pari historique

Toute l'industrie compile pareil depuis 60 ans : `texte → AST → IR → codegen →
binaire figé`. **Juv attaque ce schéma lui-même.**

---

## 1. Les 7 inventions fondatrices de Juv

### I-1. Le Graphe Sémantique Persistant (GSP) — *tuer l'AST et l'IR*

**Le problème de fond :** AST et IR sont des structures *figées et jetables*.
On compile, on optimise, on jette toute l'intelligence acquise. Chaque build
recommence de zéro. L'optimiseur est amnésique.

**L'invention Juv :** le programme n'est jamais un texte compilé — c'est un
**hypergraphe sémantique persistant** où :

- Fonctions, types, contrats, traces d'exécution, preuves, métriques sont des
  **nœuds du même graphe vivant**, partagé entre éditeur, compilateur et
  runtime.
- Compiler = **réécrire le graphe** par règles de réduction, pas passer des
  passes séquentielles. L'optimisation est un moteur de réécriture de graphe
  qui converge vers une forme minimale *prouvée équivalente*.
- Le graphe **survit entre les compilations** : il mémorise ce qui a été prouvé,
  mesuré, optimisé. La 2ᵉ compilation d'un projet part de là où la 1ʳᵉ s'est
  arrêtée — **compilation incrémentale totale**, pas incrémentale de fichiers.
- Conséquence historique : *le REPL, le débogueur, le profileur et le
  compilateur sont le même outil*, parce qu'ils manipulent le même graphe.
  C'est la fin de la séparation compile-time / run-time : un seul continuum.

**Cercle : B.** Les bases existent (moteurs de réécriture, E-graphs — voir
`egg`), mais personne n'a construit un *langage entier* sur un e-graphe
persistant unifié dev+compile+run.

### I-2. La Compilation par Égalité Saturationnelle — *tuer les passes*

**Le problème :** les compilateurs modernes enchaînent des passes dans un
ordre arbitraire figé ("phase ordering problem", problème non résolu depuis
50 ans). Chaque ordre donne du code différent ; on ne trouve jamais l'optimum.

**L'invention Juv :** remplacer le pipeline de passes par la
**saturation d'égalité** : le GSP accumule *en parallèle* toutes les formes
équivalentes du programme (loop unrollé ou pas, inline ou pas, parallélisé ou
pas), puis une fonction de coût **apprise** (pas écrite à la main) extrait la
meilleure forme *pour cette machine précise*.

- Plus d'ordre de passes → **plus de phase ordering problem. Résolu par
  construction.**
- La fonction de coût s'entraîne en continu sur les traces d'exécution réelles
  du parc de machines utilisateur (opt-in, anonymisé).
- Le compilateur **s'améliore en dormant** : entre deux builds, il continue
  d'explorer l'espace des équivalences en tâche de fond.

**Cercle : B/C.** La théorie (equality saturation) existe et est prouvée ;
l'appliquer à un langage généraliste de bout en bout serait une première
mondiale.

### I-3. Le Tissu Mémoire Auto-Descriptif (TMAD) — *tuer l'ABI et le marshaling*

**Le problème :** l'interop entre langages repose sur l'ABI C des années 1970 :
des conventions d'appel, pas de sémantique. Passer un objet Python→Rust
nécessite sérialisation ou glue code manuelle. Coût énorme, source de bugs n°1
de l'interop.

**L'invention Juv :** les données **portent leur schéma sur elles**. Chaque
bloc mémoire Juv contient un en-tête auto-descriptif compact (layout, types,
durée de vie, propriétaire, contrats) en format **TMAD** — un langage de
description binaire minimal nouveau :

- N'importe quel langage lisant un buffer TMAD **découvre** sa structure au
  runtime : zéro FFI déclarée, zéro marshaling, zéro glue.
- Un tableau Juv passé à Python est un ndarray Python **instantanément**,
  parce que les deux lisent le même schéma — le mapping est *dérivé*, pas codé.
- Les en-têtes s'allient en **chaîne de propriété** : le TMAD sait qui peut
  lire, écrire, libérer — la sécurité mémoire devient *portable entre langages*,
  ce qui n'existe nulle part aujourd'hui.

**Cercle : B.** C'est le Component Model WASM poussé à sa conclusion logique
que personne n'ose : supprimer la frontière.

### I-4. Le Protocole de Pont Sémantique (PPS) — *tuer la FFI*

Au-delà des données (I-3), il faut faire communiquer les **comportements**.
PPS est un protocole nouveau où les langages n'exposent pas des fonctions mais
des **capacités sémantiques** :

- Un module déclare : `capacité : trier, entrée : séquence(T), sortie :
  séquence(T) ordonnée, complexité : O(n log n), effets : aucun`.
- Juv résout les appels **sémantiquement** : `trier(liste)` peut s'exécuter en
  C, Rust, ou dans le navigateur — le runtime choisit selon le coût, la
  localité, la disponibilité. Le code Juv ne nomme jamais le langage cible.
- C'est de l'interop par **intention**, pas par symbole. Aucun langage au monde
  ne fait ça nativement.

**Cercle : C pour la vision complète, B pour un sous-ensemble** (capacités
déclaratives simples = faisable).

### I-5. L'Exécution Causale — *tuer le thread, le GIL, l'async*

**Le problème :** threads, locks, async/await, acteurs — 5 modèles de
concurrence incompatibles que le développeur doit choisir et gérer à la main.
Le GIL de Python est le symptôme d'un échec de conception.

**L'invention Juv :** l'ordre d'exécution est **dérivé du graphe de causalité
des données**, jamais écrit par le développeur :

- Pas de `par for`, pas de `spawn`, pas de `await` : l'écriture `x` puis `y =
  f(x)` crée une arête causale dans le GSP ; le runtime **matérialise le
  parallélisme maximal** automatiquement, sur n'importe quel matériel.
- Les effets de bord sont des nœuds explicitement ordonnés — la seule chose
  que le programmeur exprime c'est la causalité qu'il *veut* ; tout le reste
  est libre.
- Sur 1 cœur : exécution séquentielle optimale. Sur GPU : le même code devient
  des milliers de lanes. **La scalabilité n'est plus une décision.**

**Cercle : C.** Des précurseurs existent (dataflow, SISAL — morts dans les
années 80 faute de matériel). Le matériel d'aujourd'hui rend l'idée enfin
viable. Personne n'a réessayé sérieusement depuis.

### I-6. La Cristallisation Dynamique des Types — *tuer le débat statique/dynamique*

**Le problème :** statique = sûr mais rigide ; dynamique = souple mais fragile.
Tous les langages choisissent un camp. Les solutions "graduelles" (TypeScript,
mypy) sont des rustines, pas une unification.

**L'invention Juv :** les types sont des **états de matière** :

- À l'écriture, un type est **gazeux** : il accepte tout, le code tourne.
- À chaque exécution tracée, le type **se refroidit** : les observations
  réelles resserrent l'ensemble des valeurs possibles.
- En production, le type est **cristallisé** : statique, prouvé, compilé en
  code natif — et la preuve s'appuie sur les *millions d'exécutions réelles*
  observées, pas seulement sur l'analyse statique (qui bute sur Rice).
- Le glaçage est **bidirectionnel** : un type cristallisé peut être re-fondu
  par l'utilisateur pour refactorer, puis re-cristalliser ailleurs.
- Conséquence : **la suite de tests fait partie du système de types.** Chaque
  test qui passe renforce les preuves. Tester = typer.

**Cercle : B.** Le concept précis (types appris par exécution massive +
cristallisation) n'a été industrialisé par personne.

### I-7. Le Binaire Germe (Germe-Code) — *tuer le binaire figé*

**Le problème :** un exécutable est mort au moment où il est produit : figé
pour x86-64, pour une hiérarchie mémoire, pour un jeu d'instructions. Sur une
autre machine, il est sous-optimal ou inutilisable.

**L'invention Juv :** on ne distribue pas un binaire mais un **Germe** — un
programme compact contenant le GSP réduit + une fonction de coût + les preuves,
qui **germine sur la machine cible** :

- À l'installation (ou en continu), le Germe éclot en code machine optimal
  *pour ce CPU précis* : sa hiérarchie cache, son SIMD, ses cœurs, sa RAM.
- Le même Germe éclot différemment sur un PC 4 Go sans GPU et sur un
  serveur 128 cœurs — **la portabilité ET la performance optimale, sans
  compromis**, ce que personne ne possède.
- Le Germe **continue de muter** : il ré-optimise à chaud selon les vraies
  charges, puis recristallise. Le logiciel n'est jamais fini de compiler.

**Cercle : C.** Super-optimisation continue distribuée : frontière de la
recherche, réalisable en version restreinte (germination à l'install).

---

## 2. Ce que Juv refuse de reprendre — et les paris associés

| Héritage rejeté | Remplacement Juv | Pari |
|---|---|---|
| AST → passes → IR → binaire | GSP + saturation d'égalité | I-1, I-2 |
| ABI C / FFI déclarative | TMAD auto-descriptif + PPS sémantique | I-3, I-4 |
| Threads / async / acteurs | Exécution causale dérivée | I-5 |
| Typage statique OU dynamique | Cristallisation par exécution | I-6 |
| Binaire figé par plateforme | Germe auto-adaptatif | I-7 |
| GC global ou ownership fixe | Propriété négociée par région causale | dérivé de I-5 |
| Vérification statique seule (Rice) | Preuves alimentées par traces réelles | dérivé de I-6 |

**Le pari fondateur :** les grandes limites (Rice, phase ordering, marshaling,
choix de concurrence) ne sont pas infranchissables — elles sont des artefacts
du schéma *compile-once, run-forever*. En fusionnant compilation et exécution
en un continuum sur un graphe persistant, ces limites **changent de nature** :
de murs, elles deviennent des compromis réglables.

---

## 3. Limites à casser — analyse franche

| Limite "infranchissable" | Statut réel | Stratégie Juv |
|---|---|---|
| Rice : tout prouver statiquement | Vrai mur théorique | Contournement honnête : cristallisation = preuve *inductiv e sur traces* + gardes. On ne casse pas Rice, on le rend inopérant en pratique |
| Phase ordering problem | Problème ouvert 50 ans | Résolu par construction via saturation d'égalité (I-2) — littérature prouvée |
| Surcoût d'interop | Mur industriel | TMAD supprime la frontière au lieu de la franchir vite |
| Portabilité vs performance | Compromis dogmatique | Germe : les deux simultanément |
| Adoption : "encore un langage" | Mur social | Syntaxe-famille Python + interop = les gens viennent pour la compatibilité, restent pour la puissance |
| Complexité de construction | Mur pratique | Cercle A d'abord : voir §4 |

**Honnêteté :** Rice reste vrai. On ne prouvera jamais *tout*. Le génie de
I-6 est de déplacer le champ de bataille : prouver 95 % statiquement +
observer 4,9 % + garder 0,1 % = en pratique mieux que 100 % d'un langage
dynamique.

---

## 4. Plan de construction — l'ambition séquencée

Impossible de tout inventer d'un coup. Chaque jalon livre une invention
*utilisable seule*.

| Jalon | Invention livrée | Démonstration du "casser de limite" |
|---|---|---|
| **M0 — Langue** | Syntaxe Juv (famille Python) + sémantique causale sur papier | Grammaire + 20 programmes d'exemple |
| **M1 — GSP** | Moteur d'hypergraphe persistant + parseur → GSP | Le graphe survit entre sessions |
| **M2 — Exécution causale** | Évaluateur sur GSP : le parallélisme émerge tout seul | Même code : 1 cœur ↔ 8 cœurs, zéro annotation |
| **M3 — Saturation** | Réécriture + extraction par coût | Benchmark : code équivalent optimal trouvé sans passes |
| **M4 — Cristallisation** | Types appris par traces → codegen statique | Code prototypé dyn → cristallisé ≈ vitesse C |
| **M5 — TMAD** | Buffers auto-descriptifs + lecteur C/Python | Python lit un tableau Juv sans FFI écrite |
| **M6 — Germe v0** | Install-time specialization | Même artefact, optimal sur 2 machines différentes |
| **M7 — PPS** | Appels par capacité sémantique | `trier` résolu en C ou Rust selon le contexte |
| **M8+ — Frontière** | Coût appris, germination continue, GPU, distribué | Recherche ouverte |

**Implémentation :** Rust pour le moteur GSP/runtime (performance +
sécurité pour construire). Aucune dépendance structurante à LLVM au début :
le codegen M4 peut émettre du C d'abord (C comme assembleur portable) — ce
n'est pas copier, c'est une rampe de lancement remplaçable plus tard par le
codegen propre à Juv.

**Machine 8 Go sans GPU :** suffisante pour M0–M5. Le graphe persistant
est justement conçu pour travailler par fragments — gros avantage du GSP.

### 4bis. La contrainte matérielle comme doctrine d'optimisation

Machine de développement réelle : **i7-870 (2009), 4 cœurs, 8 Go RAM,
GeForce 210 (≈ pas de GPU)**. Cette limitation devient un avantage
stratégique délibéré, calqué sur l'histoire des langages qui ont survécu
(C né sur ~24 Ko de RAM, Lua conçu pour l'embarqué minimal) :

- **Règle de conception "Juv-870"** : tout composant de Juv (compilateur,
  runtime, GSP) doit tourner confortablement sur la machine de dev.
  Si ça rame ici, c'est un défaut de conception, pas un défaut de machine.
- **Machine plancher cible** : 4 Go RAM, 1 cœur CPU, sans GPU. Un
  programme Juv doit être *utilisable* sur ce plancher — le Germe éclot
  simplement en version minimale. C'est la preuve vivante de I-7.
- **Optimisation native par construction** : un runtime conçu pour 8 Go
  sera exceptionnel sur 64 Go ; l'inverse est faux. L'industrie optimise
  en descendant ; Juv optimise en partant du bas — **avantage structurel
  inimitable par les langages nés sur des serveurs**.
- **Ce qui dépasse la machine** (entraînement de la fonction de coût,
  benchmarks multiplateformes, scaling GPU) : déporté sur CI cloud gratuite
  (GitHub Actions) ou offloading pair-à-pair — le GSP fragmenté rend ce
  déport naturel.
- **Métrique interne** : chaque jalon publie sa consommation mesurée sur
  l'i7-870 (RAM pic, temps de compile, overhead runtime). Le tableau de
  bord "Juv sur Juv-870" est un artefact marketing autant que technique :
  *"conçu sur du matériel de 2009"* est un argument d'adoption.

---

## 5. Critères de succès révisés — « records à pulvériser »

1. **Interop** : passer une structure riche Juv↔Python avec **zéro ligne**
   de code de liaison écrite par l'utilisateur. Record actuel : ~zéro
   langage y arrive.
2. **Concurrence** : un programme Juv naïf (sans annotation) qui exploite
   >90 % des cœurs disponibles. Record : Python ≈ 1 cœur (GIL).
3. **Optimisation** : égalité-saturation qui bat `-O3` sur des noyaux
   numériques, sans aucune passe écrite à la main.
4. **Portabilité** : 1 Germe → 5 plateformes, chaque fois dans le top 10 %
   de performance natif.
5. **Progression** : le même fichier source servant de prototype dynamique
   puis de binaire statique prouvé, sans réécriture.

---

## 6. Risques révisés

- **R1 — Chaque invention peut être un trou de recherche de 10 ans.**
  Mitigation : la séquence M1→M7 rend chaque pari *abandonnable* ; un jalon
  qui échoue laisse les précédents utiles.
- **R2 — La saturation d'égalité explose en mémoire.** Connu dans la
  littérature ; mitigation : extraction bornée, heuristiques de pruning,
  fragments de graphe.
- **R3 — L'exécution causale peut générer un ordonnancement sous-optimal
  dans les cas dégénérés.** Mitigation : annotations de causalité
  optionnelles comme échappatoire explicite.
- **R4 — Le TMAD impose un overhead d'en-tête.** Mitigation : compression
  de schéma partagé, zones TMAD vs zones brutes opt-in.
- **R5 — Vision trop grande pour une personne.** Vrai. Mitigation : le doc
  est conçu pour recruter — chaque invention est un projet publiable et
  attirant en soi.

---

## 7. Questions pour la revue Cognition

1. Le GSP unifié dev+compile+run : existe-t-il un précédent complet, ou
   est-ce bien une première ?
2. Saturation d'égalité sur un langage généraliste complet : quelle
   taille de sous-ensemble rend M3 démontrable en semaines, pas en années ?
3. TMAD : quelles garanties de sécurité doivent figurer dans l'en-tête
   pour que des langages à modèles mémoire opposés (GC vs ownership)
   puissent partager un buffer sans UB ?
4. Cristallisation : comment borner formellement le risque qu'un type
   "cristallisé sur traces" soit faux sur des entrées jamais vues ?
   (distance d'entrée, fuzzing couplé à la cristallisation ?)
5. Exécution causale : quel formalisme (graphe de données, Kahn networks,
   pi-calcul restreint) garantit la déterminabilité des résultats ?
6. Est-ce que "compilation = réécriture qui converge" peut garantir la
   terminaison (confluence des règles) — quel ordre sur les règles ?
7. Germe : quelle taille minimale du GSP réduit embarqué pour que
   l'éclosion soit < 1 s sur machine modeste ?
8. Quelles inventions parmi I-1…I-7 ont déjà été tentées et enterrées —
   et pourquoi ont-elles échoué ? (étude des morts pour éviter leurs
   erreurs)
