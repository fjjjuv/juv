# Politique de sécurité — Juv

**Français** · [English](SECURITY.md)

## Versions supportées

| Version | Supportée |
|---|---|
| dernière release (cible de `juv update`) | ✅ |
| toute version antérieure | ❌ — mettre à jour d'abord |

Seule la dernière release reçoit des correctifs ; le mécanisme de mise
à jour (`juv update`) est le canal de patch. La version courante
supportée est publiée en direct sur
[`latest.json`](https://gist.github.com/fjjjuv/c4f857b160531867ff54364cb45ce685#file-latest-json)
— le même JSON que lit l'updater.

## Signaler une vulnérabilité

**Ne pas ouvrir d'issue publique.** Signaler en privé :

1. **Préféré** — GitHub *Security → Report a vulnerability*
   (avis privé sur ce dépôt), ou
2. message direct à **fjjjuv** sur GitHub.

Inclure : version affectée (`juv --version`), OS, impact estimé, et un
reproducteur minimal ou une preuve de concept. Accusé de réception dès
que possible, évaluation de sévérité, puis correctif ou décision
documentée. Crédit dans les notes de version sauf demande d'anonymat.

## Périmètre — ce qui est et n'est pas un bug

`juv` est une **toolchain qui exécute du code par conception** :
`juv run` compile et lance des programmes `.juv` arbitraires avec les
droits de l'utilisateur, les ponts `foreign`/`import` (dlopen, Python,
JS, C…) chargent volontairement du code natif, et `juv build` produit
des exécutables. *« Ce programme .juv peut faire X sur ma machine »*
est le comportement attendu — comme Python ou C.

**Dans le périmètre** : problèmes de chaîne d'approvisionnement ou
d'installateur (assets de release altérés, détournement du PATH par
l'installeur, défauts non sûrs), élévation de privilèges *au-delà* du
modèle documenté (ex. `juv ide` écrivant hors des dossiers de config
IDE, installeur touchant des emplacements système), corruption
silencieuse de données utilisateur (`settings.json`, `.gspdb`),
secrets écrits dans les logs ou les binaires.

**Hors périmètre** : un programme `.juv` qui fait ce qu'on lui demande,
idées de durcissement théoriques sans PoC, vulnérabilités des
toolchains installées par l'utilisateur (SDK Android, rustup, JDK) ou
des IDE eux-mêmes.
