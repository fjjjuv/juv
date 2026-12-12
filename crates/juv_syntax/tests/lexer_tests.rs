//! Tests unitaires du lexer (indentation incluse).

use juv_syntax::lex;
use juv_syntax::TokenKind as T;

fn kinds(src: &str) -> Vec<T> {
    lex(src).unwrap().into_iter().map(|t| t.kind).collect()
}

#[test]
fn simple_line() {
    let k = kinds("x = 1\n");
    assert_eq!(
        k[..4],
        [T::Ident("x".into()), T::Assign, T::Int(1), T::Newline]
    );
}

#[test]
fn indent_dedent() {
    let k = kinds("def f():\n    return 1\nprint(0)\n");
    assert!(k.contains(&T::Indent));
    assert!(k.contains(&T::Dedent));
    // Dedent generated before print
    let di = k.iter().position(|t| *t == T::Dedent).unwrap();
    let pi = k
        .iter()
        .position(|t| *t == T::Ident("print".into()))
        .unwrap();
    assert!(di < pi);
}

#[test]
fn comments_and_blank_lines() {
    let k = kinds("# rien\n\nx = 1 # inline\n");
    assert_eq!(k[0], T::Ident("x".into()));
}

#[test]
fn operators_two_chars() {
    let k = kinds("a = 1 == 1 and 2 != 3 or 4 <= 5 and 6 >= 7\n");
    for want in [T::Eq, T::Ne, T::Le, T::Ge, T::And, T::Or] {
        assert!(k.contains(&want), "manque {want:?}");
    }
}

#[test]
fn strings_and_arrow() {
    let k = kinds("def f() -> int:\n    return \"a\\n\"\n");
    assert!(k.contains(&T::Arrow));
    assert!(k.contains(&T::Str("a\n".into())));
}

#[test]
fn bad_indent_is_error() {
    // indent of 3 spaces after a block of 4 → inconsistent
    assert!(lex("def f():\n    a = 1\n   b = 2\n").is_err());
}

#[test]
fn unterminated_string_is_error() {
    assert!(lex("x = \"abc\n").is_err());
}

#[test]
fn floats_and_keywords() {
    let k = kinds("y = 2.5\nz = none\nif true:\n    pass2 = 1\n");
    assert!(k.contains(&T::Float(2.5)));
    assert!(k.contains(&T::NoneLit));
    assert!(k.contains(&T::Bool(true)));
    assert!(k.contains(&T::Ident("pass2".into())));
}
