//! Stress 3 — diagnostics under load: positions stay exact at
//! scale (stmt non-dedup), deep nesting, seq/par parity, hints
//! in a big namespace, TCO after the eval_stmt split.

use juv_eval::{run_module, set_par_budget, EvalError};
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

fn err(src: &str) -> EvalError {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).unwrap_err()
}

fn ok(src: &str) {
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).unwrap();
}

/// 500 good stmts then a typo on the last line — no drift.
#[test]
fn error_at_line_501_reports_501() {
    let mut src = String::new();
    for i in 0..500 {
        src.push_str(&format!("v{i} = {i}\n"));
    }
    src.push_str("pritn(v499)\n");
    let e = err(&src);
    assert_eq!(e.line, 501, "position drifted: {e:?}");
    assert!(e.hint.unwrap().contains("print"));
}

/// The dedup regression at scale: N identical stmts → N distinct
/// nodes (each keeps its own line for error reporting).
#[test]
fn identical_stmts_2000_stay_distinct() {
    let mut src = String::new();
    for _ in 0..2000 {
        src.push_str("x = 1\n");
    }
    let m = parse_source(&src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    let assigns = (0..g.len() as u32)
        .filter(|&i| matches!(g.kind(i), juv_gsp::NodeKind::Assign { .. }))
        .count();
    assert_eq!(assigns, 2000, "stmt intern must not dedup");
}

/// The first of 2000 identical failing stmts errors at line 1
/// (not at the deduplicated "winner" position of another copy).
#[test]
fn identical_failing_stmts_error_at_first() {
    let mut src = String::new();
    for _ in 0..2000 {
        src.push_str("x = nopenope\n");
    }
    let e = err(&src);
    assert_eq!(e.line, 1, "{e:?}");
}

/// 30 nested `if`s, the failing stmt at the bottom — exact line.
#[test]
fn error_30_nested_ifs_position() {
    let mut src = String::from("x = 1\n");
    for i in 0..30 {
        src.push_str(&"    ".repeat(i));
        src.push_str("if x == 1:\n");
    }
    src.push_str(&"    ".repeat(30));
    src.push_str("boom\n");
    let e = err(&src);
    assert_eq!(e.line, 32, "{e:?}");
}

/// Parallel dict branches vs sequential run: identical position.
#[test]
fn seq_and_par_report_same_position() {
    let src = "a = {\"x\": 1, \"y\": zzz}\n";
    set_par_budget(0);
    let e1 = err(src);
    set_par_budget(8);
    let e2 = err(src);
    set_par_budget(usize::MAX); // tests default: uninitialized
    assert_eq!((e1.line, e1.col), (e2.line, e2.col));
    assert_eq!(e1.line, 1);
}

/// Suggestion under a fat namespace: 200 bound names, typo →
/// the closest one (not just any candidate).
#[test]
fn did_you_mean_among_200_bound_names() {
    let mut src = String::new();
    for i in 0..200 {
        src.push_str(&format!("counter_{i} = {i}\n"));
    }
    src.push_str("counter_199a\n");
    let e = err(&src);
    assert_eq!(e.line, 201);
    assert_eq!(e.hint.as_deref(), Some("did you mean 'counter_199'?"));
}

/// 50-deep call chain: error inside the bottom fn reports ITS
/// body line (102), not the outer call line.
#[test]
fn error_50_deep_call_chain() {
    let mut src = String::new();
    for i in 0..50 {
        src.push_str(&format!("def f{i}(n):\n    return f{}(n + 1)\n", i + 1));
    }
    src.push_str("def f50(n):\n    return boom(n)\nf0(0)\n");
    let e = err(&src);
    assert_eq!(e.line, 102, "{e:?}");
}

/// Post-split regression: the trampoline still handles 20k
/// tail calls (guard at 5000 only for NON-tail recursion).
#[test]
fn tco_20000_still_trampolines() {
    ok("def l(n, a):\n    if n == 0:\n        return a\n    return l(n - 1, a + n)\nassert l(20000, 0) == 200010000\n");
}
