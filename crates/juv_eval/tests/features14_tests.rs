//! Sets `{1, 2}`: literal, comprehension, algebra, iteration.
use juv_eval::Session;

fn evals(src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src).ok()?
}
fn evals_in(s: &mut Session, src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    s.eval_source(src).unwrap()
}
fn err(src: &str) -> bool {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src).is_err()
}

#[test]
fn set_literal() {
    assert_eq!(evals("{3, 1, 2, 1}").unwrap(), "{1, 2, 3}");
    assert_eq!(evals("len({1, 1, 1})").unwrap(), "1");
    assert_eq!(evals("set()").unwrap(), "set()");
}

#[test]
fn set_vs_dict() {
    assert_eq!(evals("{1: 2}").unwrap(), "{1: 2}");
    assert_eq!(evals("{}").unwrap(), "{}");
    assert_eq!(evals("type({1})").unwrap(), "set");
    assert_eq!(evals("type({1: 2})").unwrap(), "dict");
}

#[test]
fn set_membership() {
    assert_eq!(evals("1 in {1, 2}").unwrap(), "true");
    assert_eq!(evals("9 in {1, 2}").unwrap(), "false");
    assert_eq!(evals("9 not in {1, 2}").unwrap(), "true");
}

#[test]
fn set_mutations() {
        assert_eq!(
        evals("mut s = set()\ns.add(3)\ns.add(1)\ns").unwrap(),
        "{1, 3}"
    );
    assert_eq!(
        evals("mut s = {1, 2}\ns.discard(2)\ns").unwrap(),
        "{1}"
    );
    assert_eq!(
        evals("mut s = {1, 2}\ns.remove(2)\ns").unwrap(),
        "{1}"
    );
}

#[test]
fn set_algebra() {
    assert_eq!(evals("union({1, 2}, {2, 3})").unwrap(), "{1, 2, 3}");
    assert_eq!(evals("inter({1, 2, 3}, {2, 4})").unwrap(), "{2}");
    assert_eq!(evals("diff({1, 2, 3}, {2})").unwrap(), "{1, 3}");
    assert_eq!(evals("union([1, 2], {2, 3})").unwrap(), "{1, 2, 3}");
}

#[test]
fn set_comprehension() {
    assert_eq!(
        evals("{x * x for x in [1, 2, 3, 2]}").unwrap(),
        "{1, 4, 9}"
    );
    assert_eq!(
        evals("{x for x in range(10) if x % 3 == 0}").unwrap(),
        "{0, 3, 6, 9}"
    );
}

#[test]
fn set_iteration_sorted() {
    // BTreeSet → deterministic sorted order (I-5 causality)
    let mut s = Session::new();
    evals_in(&mut s, "mut out = []\nfor k in {5, 1, 9}:\n    out.push(k)\n");
    assert_eq!(evals_in(&mut s, "out").unwrap(), "[1, 5, 9]");
}

#[test]
fn set_conversions() {
    assert_eq!(evals("set([1, 1, 2])").unwrap(), "{1, 2}");
    assert_eq!(evals("set(\"aab\")").unwrap(), "{a, b}");
    assert_eq!(evals("set({\"a\": 1, \"b\": 2})").unwrap(), "{a, b}");
    assert_eq!(evals("list({3, 1, 2})").unwrap(), "[1, 2, 3]");
}

#[test]
fn set_unhashable_errors() {
    assert!(err("{[1], 2}"));
    assert!(err("set([[1]])"));
}
