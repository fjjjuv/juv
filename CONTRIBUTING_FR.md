# Contribuer à Juv

**Français** · [English](CONTRIBUTING.md)

Merci de l'intérêt. Juv est un workspace Rust **zéro dépendance** —
les règles ci-dessous existent pour que ça reste vrai.

## Avant tout

- Lire [GOVERNANCE.md](GOVERNANCE.md) (vision + règles de décision)
  et [TRACKING.md](TRACKING.md) (ce qui est ouvert — les `[ ]`
  forment le vrai backlog).
- Chercher dans les issues/PR existantes avant d'en ouvrir une.

## Installation

```bash
git clone https://github.com/fjjjuv/juv.git && cd juv
cargo build            # debug
cargo test --workspace # tous les tests doivent rester verts
./target/debug/juv.exe run examples/fib.juv
```

Rust **stable**, `windows-gnu` est la toolchain de référence (un job
CI MSVC existe aussi). Pas de `cargo add` — **zéro dépendance
externe, règle dure** : std uniquement.

## Les règles qui font accepter une PR

- **≤ ~150 lignes par fichier source** — on scinde en sous-module
  plutôt que de faire grossir.
- **Messages d'erreur en français**, commentaires en français quand
  ils expliquent le *pourquoi*.
- Nouvelle feature = **test unitaire + golden e2e**
  (`juv test tests/golden`) + une ligne dans `TRACKING.md`
  (détail dans `JOURNAL.md` pour les grosses salves).
- Docs : le fichier anglais est canonique + miroir `_FR` synchronisé
  (liens croisés en tête des deux).
- `cargo build` + `cargo test` doivent rester verts.

## Pull requests

1. Fork / branche, commits petits et focalisés.
2. Décrire le **pourquoi**, pas le quoi — lier l'issue.
3. La CI (`.github/workflows/ci.yml`) doit passer : matrix
   Windows/Linux/macOS.
4. Une feature par PR — pas de refactor en passant.

## Signaler un bug

Issue : attendu vs réel, `juv --version`, OS, `.juv` minimal qui
reproduit. Problème de sécurité → **pas** d'issue publique —
voir [SECURITY.md](SECURITY.md).

## Code de conduite

Tout se passe sous [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
