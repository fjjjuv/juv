//! Tests M1.8 : lambdas/closures, map/filter/reduce, sorted+key,
//! multi-assign, for k,v sur dict, str find/count, any/all.

use juv_eval::Session;

fn eval_str(src: &str) -> String {
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}

fn runs_ok(src: &str) -> bool {
    let Ok(m) = juv_syntax::parse_source(src) else {
        return false;
    };
    let mut g = juv_gsp::Graph::new();
    let root = juv_gsp::lower_module(&mut g, &m);
    juv_eval::run_module(&g, root).is_ok()
}

// ---- Lambdas / closures ----

#[test]
fn lambda_basic() {
    assert_eq!(eval_str("map(lambda x: x * 2, [1, 2, 3])"), "[2, 4, 6]");
}

#[test]
fn lambda_closure_capture() {
    // Portée lexicale : la lambda capture `n` de l'env de `make_adder`.
    assert!(runs_ok(
        "def make_adder(n):\n    lambda x: x + n\n\
         add5 = make_adder(5)\nadd7 = make_adder(7)\n\
         assert add5(10) == 15\nassert add7(10) == 17\n"
    ));
}

#[test]
fn lambda_zero_arg() {
    assert_eq!(eval_str("(lambda: 42)()"), "42");
}

#[test]
fn lambda_wrong_arity() {
    assert!(!runs_ok("f = lambda x, y: x\nf(1)\n"));
}

// ---- HOF ----

#[test]
fn hof_map_filter_reduce() {
    assert_eq!(eval_str("filter(lambda x: x > 2, [1, 5, 2, 8])"), "[5, 8]");
    assert_eq!(eval_str("reduce(lambda a, b: a + b, [1, 2, 3, 4], 0)"), "10");
    assert_eq!(eval_str("reduce(lambda a, b: a * b, [1, 2, 3, 4])"), "24");
}

#[test]
fn hof_reduce_empty_err() {
    assert!(!runs_ok("print(reduce(lambda a, b: a, []))\n"));
}

#[test]
fn sorted_with_key() {
    // Tri stable par clé (len) ; clés hétérogènes → num < str.
    assert_eq!(
        eval_str("sorted([\"bb\", \"a\", \"ccc\"], lambda w: len(w))"),
        "[a, bb, ccc]"
    );
    assert_eq!(
        eval_str("sorted([[2, \"b\"], [1, \"a\"]], lambda p: p[0])"),
        "[[1, a], [2, b]]"
    );
}

#[test]
fn sorted_kwargs() {
    // `sorted(l, key=, reverse=)` — kwargs routés vers hofsort.
    assert_eq!(eval_str("sorted([3, 1, 2], reverse=true)"), "[3, 2, 1]");
    assert_eq!(eval_str("sorted([3, 1, 2], reverse=false)"), "[1, 2, 3]");
    assert_eq!(
        eval_str("sorted([\"bb\", \"a\", \"ccc\"], key=lambda w: len(w))"),
        "[a, bb, ccc]"
    );
    assert_eq!(
        eval_str(
            "sorted([[2, \"b\"], [1, \"a\"]], key=lambda p: p[0], reverse=true)"
        ),
        "[[2, b], [1, a]]"
    );
    // key + reverse : tri par clé puis retourné (sémantique Python).
    assert_eq!(
        eval_str("sorted([1, -3, 2], key=abs, reverse=true)"),
        "[-3, 2, 1]"
    );
    // Kwarg inconnu → erreur nette.
    assert!(!runs_ok("print(sorted([1], bogus=1))\n"));
}

// ---- Multi-assign ----

#[test]
fn multi_assign() {
    assert!(runs_ok("a = b = c = 7\nassert a == 7 and b == 7 and c == 7\n"));
    // évaluée UNE fois : la même liste est partagée
    assert!(runs_ok(
        "x = y = [1]\npush(x, 2)\nassert y == [1, 2], \"partage\"\n"
    ));
}

// ---- for k, v sur dict ----

#[test]
fn for_dict_pairs() {
    // `for k, v in d` itère les paires triées par clé.
    let mut s = Session::new();
    s.eval_source("out = []\n").unwrap();
    s.eval_source("for k, v in {\"b\": 2, \"a\": 1}:\n    push(out, k + str(v))\n")
        .unwrap();
    assert_eq!(s.eval_source("out\n").unwrap().unwrap(), "[a1, b2]");
}

// ---- str find/count + any/all ----

#[test]
fn str_find_count() {
    assert_eq!(eval_str("find(\"hello\", \"ll\")"), "2");
    assert_eq!(eval_str("find(\"hello\", \"z\")"), "-1");
    assert_eq!(eval_str("find(\"héllo\", \"l\")"), "2"); // index en chars, pas bytes
    assert_eq!(eval_str("count(\"banana\", \"an\")"), "2");
    assert_eq!(eval_str("count(\"aaa\", \"a\")"), "3");
}

#[test]
fn any_all() {
    assert_eq!(eval_str("any([0, 0, 3])"), "true");
    assert_eq!(eval_str("any([])"), "false");
    assert_eq!(eval_str("all([1, 2, 0])"), "false");
    assert_eq!(eval_str("all([1, \"a\"])"), "true");
}

// ---- Round-trip persistance lambda ----

#[test]
fn persist_roundtrip_lambda() {
    let src = "f = lambda x, y: x * y\na = b = f(2, 3)\n";
    let m = juv_syntax::parse_source(src).unwrap();
    let mut g = juv_gsp::Graph::new();
    juv_gsp::lower_module(&mut g, &m);
    let txt = juv_gsp::persist::to_string(&g);
    let mut cursor = std::io::Cursor::new(txt.as_bytes());
    let g2 = juv_gsp::persist::load(&mut cursor).unwrap();
    assert_eq!(juv_gsp::persist::to_string(&g2), txt);
}
