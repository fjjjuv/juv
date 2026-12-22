# Contribuer à Juv

**Français** · [English](CONTRIBUTING.md)

Merci de l'intérêt — **chaque contribution compte**, même une
coquille corrigée, une doc ajustée ou un exemple traduit. Juv
est un jeune projet solo et on sera vraiment contents d'accueillir
des nouvelles têtes. Les règles ci-dessous existent pour garder
le projet propre ; elles sont simples à suivre, et si tu doutes
que ta modif rentre dedans, ouvre une issue et on en discute.

## Avant tout

- Lire [GOVERNANCE.md](GOVERNANCE.md) (vision + règles de décision)
  et [TRACKING.md](TRACKING.md) (ce qui est ouvert — les `[ ]`
  forment le vrai backlog).
- Chercher dans les issues/PR existantes avant d'en ouvrir une.
- Sortie de version ? Lire [RELEASING_FR.md](RELEASING_FR.md)
  d'abord — les noms d'assets sont un contrat (site, README et
  `juv update` en dépendent).

## Installation

```bash
git clone https://github.com/fjjjuv/juv.git && cd juv
cargo build            # debug
cargo test --workspace # tous les tests doivent rester verts
./target/debug/juv.exe run examples/01-premiers-pas/fib.juv
```

Rust **stable**, `windows-gnu` est la toolchain de référence (un job
CI MSVC existe aussi). Pas de `cargo add` — **zéro dépendance
externe, règle dure** : std uniquement. Une exception reste
théoriquement possible, mais elle demande une discussion avant —
ouvre une issue plutôt que de glisser ça dans une PR.

## Les règles de la maison

Les petites corrections (fautes, docs, exemples) n'ont pas besoin
de tout cocher — précise juste ce que tu as touché dans la PR.

- **≤ ~150 lignes par fichier source** — on scinde en sous-module
  plutôt que de faire grossir.
- **Messages d'erreur en français** par défaut, commentaires en
  français quand ils expliquent le *pourquoi*.
- Nouvelle feature = **test unitaire + golden e2e**
  (`juv test tests/golden`) + une ligne dans `TRACKING.md`
  (détail dans `JOURNAL.md` — journal local, non versionné).
- Docs : le fichier anglais est canonique + miroir `_FR` synchronisé
  (liens croisés en tête des deux).
- `cargo build` + `cargo test` doivent rester verts.

## Traductions bienvenues

Juv parle français d'abord, anglais sur demande — toute aide pour
élargir est la bienvenue :

- **CLI** : `JUV_LANG=en` bascule les bannières/messages de statut.
  La machinerie est `crates/juv_cli/src/lang.rs` (`t("fr", "en")`) —
  couvrir plus de commandes/messages est une excellente première
  PR. Les messages d'erreur restent français par défaut (les tests
  golden en dépendent).
- **Installeur** (Inno `installer/juv.iss`) : les chaînes vivent
  dans `[CustomMessages]` (`french.*`/`english.*`) — ajouter une
  langue = ajouter `Language.MessagesFile` + les lignes `malangue.Key=`.
- **Docs** : chaque `.md` canonique a un miroir `_FR` — les autres
  locales suivront le même suffixe `_XX`.

Une langue absente ? Ouvre une issue — ou mieux, une PR.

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
