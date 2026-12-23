//! Builtins v2: numerics, strings 2, mutable collections.
use juv_eval::Session;

fn evals(src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src).ok()?
}
fn err(src: &str) -> bool {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    Session::new().eval_source(src).is_err()
}

#[test]
fn num_bases() {
    assert_eq!(evals("hex(255)").unwrap(), "ff");
    assert_eq!(evals("bin(5)").unwrap(), "101");
    assert_eq!(evals("oct(8)").unwrap(), "10");
    assert_eq!(evals("ord(\"A\")").unwrap(), "65");
    assert_eq!(evals("chr(66)").unwrap(), "B");
    assert_eq!(evals("chr(233)").unwrap(), "é");
}

#[test]
fn num_rounding() {
    assert_eq!(evals("round(3.7)").unwrap(), "4.0");
    assert_eq!(evals("floor(3.7)").unwrap(), "3.0");
    assert_eq!(evals("ceil(3.2)").unwrap(), "4.0");
    assert_eq!(evals("sqrt(9.0)").unwrap(), "3.0");
    assert_eq!(evals("sign(-3)").unwrap(), "-1");
    assert_eq!(evals("sign(0)").unwrap(), "0");
    assert_eq!(evals("divmod(7, 2)").unwrap(), "[3, 1]");
    assert!(err("sqrt(-1)"));
    assert!(err("divmod(1, 0)"));
}

#[test]
fn str2_text() {
    assert_eq!(evals("title(\"hello world\")").unwrap(), "Hello World");
    assert_eq!(evals("zfill(\"x\", 4)").unwrap(), "000x");
    assert_eq!(evals("ljust(\"ab\", 5)").unwrap(), "ab   ");
    assert_eq!(evals("rjust(\"ab\", 5)").unwrap(), "   ab");
    assert_eq!(evals("swapcase(\"AbC\")").unwrap(), "aBc");
    assert_eq!(evals("capitalize(\"hELLO\")").unwrap(), "Hello");
}

#[test]
fn str2_tests() {
    assert_eq!(evals("isdigit(\"123\")").unwrap(), "true");
    assert_eq!(evals("isdigit(\"12a\")").unwrap(), "false");
    assert_eq!(evals("isalpha(\"abc\")").unwrap(), "true");
    assert_eq!(evals("isspace(\" \t\")").unwrap(), "true");
    assert_eq!(evals("isalnum(\"a1\")").unwrap(), "true");
    assert_eq!(evals("isdigit(\"\")").unwrap(), "false");
}

#[test]
fn index_polytype() {
    assert_eq!(evals("index(\"hello\", \"ll\")").unwrap(), "2");
    assert_eq!(evals("index([5, 9, 3], 9)").unwrap(), "1");
    assert!(err("index(\"hello\", \"zz\")"));
    assert!(err("index([1], 9)"));
}

#[test]
fn coll_mutation() {
        assert_eq!(
        evals("mut l = [3, 1]\ninsert(l, 1, 9)\nl").unwrap(),
        "[3, 9, 1]"
    );
    assert_eq!(
        evals("mut l = [3, 9, 1]\nremove(l, 1)\nl").unwrap(),
        "[3, 9]"
    );
    assert_eq!(
        evals("mut l = [1]\nextend(l, [2, 3])\nl").unwrap(),
        "[1, 2, 3]"
    );
    assert_eq!(
        evals("mut l = [3, 1, 2]\nsort(l)\nl").unwrap(),
        "[1, 2, 3]"
    );
    assert!(err("remove([1], 9)"));
}

#[test]
fn dict_coll() {
    assert_eq!(
        evals("mut d = {\"a\": 1}\nsetdefault(d, \"a\", 9)").unwrap(),
        "1"
    );
    assert_eq!(
        evals("mut d = {\"a\": 1}\nsetdefault(d, \"b\", 8)\nd").unwrap(),
        "{a: 1, b: 8}"
    );
    assert_eq!(
        evals("mut d = {\"a\": 1}\nupdate(d, {\"b\": 2})\nd").unwrap(),
        "{a: 1, b: 2}"
    );
    assert_eq!(
        evals("mut d = {\"a\": 1}\nremove(d, \"a\")\nd").unwrap(),
        "{}"
    );
}
