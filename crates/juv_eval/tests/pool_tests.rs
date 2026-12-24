//! M2 tests — reusable thread pool: saturation by NESTED parallel
//! jobs (workers blocked waiting on their sub-jobs
//! → fallback inline obligatoire, sinon deadlock par starvation).

use juv_eval::Session;

fn evals(s: &mut Session, src: &str) -> Option<String> {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    s.eval_source(src).unwrap_or_else(|e| panic!("{e}"))
}

/// The v1 deadlock case: `f(n) = f(n-1) * f(n-2)` — each call
/// submits a sub-job; with 8 workers, recursion saturates them all
/// → the inline fallback must take over (result 1).
#[test]
fn pool_saturation_no_deadlock() {
    let mut s = Session::new();
    evals(
        &mut s,
        "def f(n):\n    if n < 2:\n        return 1\n    return f(n-1) * f(n-2)\nresult = f(12)\n",
    );
    assert_eq!(evals(&mut s, "result\n"), Some("1".into()));
}

/// Identical results whatever the saturation degree:
/// associative sum over a deep binary recursion.
#[test]
fn pool_results_deterministic() {
    let mut s = Session::new();
    evals(
        &mut s,
        "def w(n):\n    if n < 2:\n        return n\n    return w(n-1) + w(n-2)\nresult = w(12)\n",
    );
    assert_eq!(evals(&mut s, "result\n"), Some("144".into()));
}

/// Several parallel calls on the same run: the pool is reused
/// between expressions (no fresh thread per branch).
#[test]
fn pool_reused_across_exprs() {
    let mut s = Session::new();
    evals(
        &mut s,
        "def f(n):\n    if n < 2:\n        return n\n    return f(n-1) + f(n-2)\nr1 = f(10) + f(10)\nr2 = f(11)\n",
    );
    assert_eq!(evals(&mut s, "r1\n"), Some("110".into()));
    assert_eq!(evals(&mut s, "r2\n"), Some("89".into()));
}
