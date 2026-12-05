# juv_syntax

**Texte → AST.** Lexer + parser écrits à la main (recursive descent),
zéro dépendance. C'est le seul crate qui connaît la syntaxe concrète
de Juv ; tout le reste du pipeline travaille sur l'AST ou le graphe.

## Fichiers

| Fichier | Rôle |
|---|---|
| `token.rs` | `TokenKind` : littéraux, mots-clés, opérateurs, Indent/Dedent |
| `ast.rs` | `Module`, `Stmt`/`StmtKind`, `Expr`/`ExprKind`, `BinOp`/`UnOp` |
| `lexer/` | `cursor.rs` (position), `scan.rs`, `line.rs`, `words.rs` |
| `parser/` | `expr.rs` (précédence), `stmt.rs`, `stmt_kw.rs`, `atom.rs`, `lit.rs`, `fstr.rs` |
| `lib.rs` | `parse_source(&str) -> Result<Module, ParseError>` |

## Points notables

- **Indentation significative** : le lexer émet `Indent`/`Dedent`
  comme Python ; sauts de ligne libres dans `()[]{}`.
- **Couverture large** : class, try/except/finally, match, décorateurs,
  compréhensions, slices, f-strings, `?`, lambdas, kwargs, `mut`.
- `BinOp`/`UnOp` convertissent vers/depuis `u8` : le GSP stocke les
  opérateurs en compact (`TryFrom<u8>` dans `ast.rs`).

Erreurs de parse en français, avec position (`Span`).
