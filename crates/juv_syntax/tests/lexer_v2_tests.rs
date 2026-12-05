//! Tests lexer v2 : lignes logiques, commentaires dans strings,
//! f-strings.

use juv_syntax::lex;
use juv_syntax::TokenKind as T;

fn kinds(src: &str) -> Vec<T> {
    lex(src).unwrap().into_iter().map(|t| t.kind).collect()
}

#[test]
fn hash_inside_string_not_comment() {
    let k = kinds("s = \"a#b\"\n");
    assert!(k.contains(&T::Str("a#b".into())));
}

#[test]
fn multiline_call_is_one_instruction() {
    // l'appel sur 3 lignes = 1 seule ligne logique → un seul Newline
    let k = kinds("x = f(\n    1,\n    2,\n)\n");
    let newlines = k.iter().filter(|t| matches!(t, T::Newline)).count();
    assert_eq!(newlines, 1);
}

#[test]
fn multiline_list() {
    let k = kinds("l = [\n    1,\n    2,\n]\n");
    assert!(k.contains(&T::LBracket));
    let newlines = k.iter().filter(|t| matches!(t, T::Newline)).count();
    assert_eq!(newlines, 1);
}

#[test]
fn fstring_token() {
    let k = kinds("x = f\"a{b}c\"\n");
    assert!(k.contains(&T::FStr("a{b}c".into())));
}

#[test]
fn dot_token() {
    let k = kinds("x = l.len\n");
    assert!(k.contains(&T::Dot));
}
