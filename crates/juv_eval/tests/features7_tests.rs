//! Tests M1.9 : try/except/finally, raise, else de boucle, params
//! par défaut, tuples sucre, return nu, list().

use juv_eval::Session;

fn eval_str(src: &str) -> String {
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}

fn run(src: &str) -> Result<(), String> {
    let m = juv_syntax::parse_source(src).map_err(|e| e.msg.clone())?;
    let mut g = juv_gsp::Graph::new();
    let root = juv_gsp::lower_module(&mut g, &m);
    juv_eval::run_module(&g, root).map_err(|e| e.to_string())
}

fn runs_ok(src: &str) -> bool {
    run(src).is_ok()
}

// ---- try / except / finally / raise ----

#[test]
fn try_catch() {
    // `ok` pré-déclaré : l'assign dans le handler remonte au scope
    // parent (assign écrit là où le nom existe déjà).
    assert!(runs_ok(
        "ok = false\ntry:\n    x = 1 / 0\nexcept e:\n    ok = true\nassert ok\n"
    ));
    // `e` persiste après le bloc (comme les vars de for)
    assert!(runs_ok("try:\n    raise \"boom\"\nexcept e:\n    pass\nassert e == \"boom\"\n"));
}

#[test]
fn try_binds_error_message() {
    assert!(runs_ok(
        "try:\n    raise \"boom 42\"\nexcept e:\n    assert e == \"boom 42\", e\n",
    ));
}

#[test]
fn try_finally_always() {
    // finally s'exécute sur le chemin normal ET sur le chemin erreur
    assert!(runs_ok(
        "log = []\n\
         try:\n    push(log, \"body\")\n\
         finally:\n    push(log, \"fin1\")\n\
         try:\n    raise \"x\"\n\
         except:\n    push(log, \"caught\")\n\
         finally:\n    push(log, \"fin2\")\n\
         assert log == [\"body\", \"fin1\", \"caught\", \"fin2\"], join(log, \",\")\n"
    ));
}

#[test]
fn try_propagates_without_except() {
    // try/finally sans except : l'erreur remonte après le finally
    let e = run("try:\n    raise \"up\"\nfinally:\n    pass\n").unwrap_err();
    assert!(e.contains("up"), "{e}");
}

#[test]
fn try_inside_fn_keeps_returns() {
    let mut s = Session::new();
    s.eval_source("def f():\n    try:\n        return 7\n    except:\n        0\n")
        .unwrap();
    assert_eq!(s.eval_source("f()\n").unwrap().unwrap(), "7");
}

#[test]
fn try_without_clauses_is_error() {
    assert!(!runs_ok("try:\n    pass\n"));
}

// ---- else de boucle ----

#[test]
fn for_else() {
    assert!(runs_ok(
        "hit = false\nfor i in range(3):\n    pass\nelse:\n    hit = true\n\
         assert hit\n"
    ));
    assert!(runs_ok(
        "hit = false\nfor i in range(5):\n    if i == 2:\n        break\n\
         else:\n    hit = true\nassert not hit\n"
    ));
}

#[test]
fn while_else() {
    assert!(runs_ok(
        "n = 0\nwhile n < 3:\n    n += 1\nelse:\n    assert n == 3\n"
    ));
}

// ---- params par défaut ----

#[test]
fn default_params() {
    let mut s = Session::new();
    s.eval_source("def f(a, b=10, c=100):\n    a + b + c\n").unwrap();
    s.eval_source("def g(a, b=a * 2):\n    a + b\n").unwrap();
    assert_eq!(s.eval_source("f(1)\n").unwrap().unwrap(), "111");
    assert_eq!(s.eval_source("f(1, 2)\n").unwrap().unwrap(), "103");
    assert_eq!(s.eval_source("f(1, 2, 3)\n").unwrap().unwrap(), "6");
    // le défaut peut référencer un param lié : `def g(a, b=a*2)`
    assert_eq!(s.eval_source("g(5)\n").unwrap().unwrap(), "15");
}

#[test]
fn default_params_arity() {
    assert!(!runs_ok("def f(a, b=1):\n    a\nf()\n")); // a requis
    assert!(!runs_ok("def f(a, b=1):\n    a\nf(1, 2, 3)\n")); // trop
    // param requis après un défaut → erreur de syntaxe
    assert!(!runs_ok("def f(a=1, b):\n    a\nf(1, 2)\n"));
}

// ---- tuples sucre ----

#[test]
fn tuple_sugar() {
    let mut s = Session::new();
    s.eval_source("x = 1, 2, 3\n").unwrap();
    s.eval_source("y = 9,\n").unwrap();
    assert_eq!(s.eval_source("x\n").unwrap().unwrap(), "[1, 2, 3]");
    assert_eq!(s.eval_source("(4, 5)\n").unwrap().unwrap(), "[4, 5]");
    assert_eq!(s.eval_source("y\n").unwrap().unwrap(), "[9]"); // 1-tuple
}

#[test]
fn tuple_swap() {
    assert!(runs_ok("a = 5\nb = 6\na, b = b, a\nassert a == 6 and b == 5\n"));
}

#[test]
fn return_tuple_unpack() {
    assert!(runs_ok(
        "def pair():\n    return 7, 8\np, q = pair()\nassert p + q == 15\n"
    ));
}

// ---- return nu + list() ----

#[test]
fn bare_return_and_list() {
    let mut s = Session::new();
    s.eval_source("def f():\n    return\n").unwrap();
    // `f()` → none : pas d'écho REPL → None
    assert_eq!(
        s.eval_source("f()\n").unwrap().unwrap_or_else(|| "none".into()),
        "none"
    );
    assert_eq!(eval_str("list(\"abc\")"), "[a, b, c]");
    assert_eq!(eval_str("list({\"b\": 1, \"a\": 2})"), "[a, b]");
    assert_eq!(eval_str("l = [1, 2]\nm = list(l)\nm"), "[1, 2]");
}
