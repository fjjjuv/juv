//! match/case — literals, captures, wildcard, lists, guards, alternatives.

use juv_eval::Session;

fn evals(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new()
        .eval_source(src)
        .unwrap()
        .unwrap_or_else(|| panic!("{src:?} : pas de valeur"))
}

fn run(src: &str) -> Result<Option<String>, String> {
    std::env::set_var("JUV_LANG", "en");
    Session::new()
        .eval_source(src)
        .map_err(|e| e.to_string())
}

#[test]
fn match_literal() {
    let mut s = Session::new();
    s.eval_source(
        "def f(n):\n  match n:\n    case 1: return \"un\"\n    case _: return \"autre\"",
    )
    .unwrap();
    assert_eq!(s.eval_source("f(1)").unwrap().unwrap(), "un");
    assert_eq!(
        evals("match 5:\n  case 5: 42\n  case _: 0"),
        "42"
    );
}

#[test]
fn match_capture_binds() {
    assert_eq!(evals("match 7:\n  case 1: 10\n  case x: x + 100"), "107");
}

#[test]
fn match_wildcard() {
    assert_eq!(evals("match \"zz\":\n  case \"a\": 1\n  case _: 2"), "2");
}

#[test]
fn match_list_destructure() {
    assert_eq!(evals("match [3, 4]:\n  case [a, b]: a * b"), "12");
    // different size → no match
    assert_eq!(evals("match [3, 4]:\n  case [a]: 1\n  case _: 2"), "2");
}

#[test]
fn match_nested_list() {
    assert_eq!(
        evals("match [1, [2, 3]]:\n  case [a, [b, c]]: a + b + c"),
        "6"
    );
}

#[test]
fn match_guard() {
    assert_eq!(
        evals("match 7:\n  case x if x > 10: \"grand\"\n  case x: \"petit\""),
        "petit"
    );
    assert_eq!(
        evals("match 20:\n  case x if x > 10: \"grand\"\n  case _: \"?\""),
        "grand"
    );
}

#[test]
fn match_alternatives() {
    assert_eq!(
        evals("match 2:\n  case 1, 2, 3: \"petit\"\n  case _: \"?\""),
        "petit"
    );
    assert_eq!(
        evals("match 9:\n  case 1, 2, 3: \"petit\"\n  case _: \"?\""),
        "?"
    );
}

#[test]
fn match_first_wins() {
    assert_eq!(
        evals("match 1:\n  case _: \"joker\"\n  case 1: \"un\""),
        "joker"
    );
}

#[test]
fn match_exhaustive_error() {
    let e = run("match 9:\n  case 1: 1").unwrap_err();
    assert!(e.contains("non-exhaustive"), "{e}");
}

#[test]
fn match_capture_in_list() {
    // capture + literal mixed in a list pattern
    assert_eq!(
        evals("match [0, 9]:\n  case [0, x]: x\n  case _: -1"),
        "9"
    );
}

#[test]
fn match_string_literal() {
    assert_eq!(evals("match \"b\":\n  case \"a\": 1\n  case \"b\": 2"), "2");
}
