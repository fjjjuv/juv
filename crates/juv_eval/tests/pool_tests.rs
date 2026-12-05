//! Tests M2 — pool de threads réutilisable : saturation par jobs
//! parallèles IMBRIQUÉS (workers bloqués à attendre leurs sous-jobs
//! → fallback inline obligatoire, sinon deadlock par starvation).

use juv_eval::Session;

fn evals(s: &mut Session, src: &str) -> Option<String> {
    s.eval_source(src).unwrap_or_else(|e| panic!("{e}"))
}

/// Le cas du deadlock v1 : `f(n) = f(n-1) * f(n-2)` — chaque appel
/// soumet un sous-job ; avec 8 workers, la récursion les sature tous
/// → le fallback inline doit prendre le relais (résultat 1).
#[test]
fn pool_saturation_no_deadlock() {
    let mut s = Session::new();
    evals(
        &mut s,
        "def f(n):\n    if n < 2:\n        return 1\n    return f(n-1) * f(n-2)\nresult = f(12)\n",
    );
    assert_eq!(evals(&mut s, "result\n"), Some("1".into()));
}

/// Résultats identiques quel que soit le degré de saturation :
/// somme associative sur une récursion binaire profonde.
#[test]
fn pool_results_deterministic() {
    let mut s = Session::new();
    evals(
        &mut s,
        "def w(n):\n    if n < 2:\n        return n\n    return w(n-1) + w(n-2)\nresult = w(12)\n",
    );
    assert_eq!(evals(&mut s, "result\n"), Some("144".into()));
}

/// Plusieurs appels parallèles sur le même run : le pool est réutilisé
/// entre expressions (pas de thread neuf par branche).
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
