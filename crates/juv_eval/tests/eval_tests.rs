//! Tests d'évaluation : on exécute et on capture via une fonction
//! `check` : on réutilise `print` ? Non — on évalue et on inspecte
//! l'env via un programme qui lève en cas d'échec.
//!
//! Stratégie : `assert_eq`-like via `fail` builtin ? Plus simple :
//! on teste via des programmes qui terminent sans erreur, et les
//! erreurs attendues sont vérifiées par EvalError.

use juv_eval::run_module;
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

/// Exécute un source Juv, retourne Ok/Err.
fn run(src: &str) -> Result<(), String> {
    let m = parse_source(src).map_err(|e| e.to_string())?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).map_err(|e| e.to_string())
}

#[test]
fn arithmetic_and_assign() {
    run("x = 1 + 2 * 3\ny = x - 10\nprint(y)\n").unwrap();
}

#[test]
fn function_call_and_return() {
    run("def add(a, b):\n    return a + b\nprint(add(2, 3))\n").unwrap();
}

#[test]
fn recursion_fib() {
    run("def f(n):\n    if n < 2:\n        return n\n    return f(n - 1) + f(n - 2)\nprint(f(10))\n")
        .unwrap();
}

#[test]
fn while_loop_with_mut() {
    run("mut i = 0\nwhile i < 5:\n    i = i + 1\nprint(i)\n").unwrap();
}

/// Régression env::assign : `m = v` dans un bloc imbriqué ≥2 niveaux
/// (`if` dans `for`, `while` dans `if`…) doit atteindre la variable
/// externe — l'ancien code ne testait que le parent immédiat et
/// avalait l'affectation dans une ombre locale perdue au bloc.
#[test]
fn assign_through_nested_scopes() {
    run("def smax(xs):\n    mut m = xs[0]\n    for x in xs:\n        if x > m:\n            m = x\n    return m\nassert smax([3, 9, 1, 7]) == 9\n").unwrap();
    run("mut m = 0\nfor x in [1, 5]:\n    if x > 2:\n        m = 99\nassert m == 99\n").unwrap();
    run("def outer():\n    mut n = 0\n    if true:\n        while n < 3:\n            n = n + 1\n    return n\nassert outer() == 3\n").unwrap();
    run("mut t = 0\nfor i in range(4):\n    if i > 1:\n        if i > 2:\n            t = t + 10\n        else:\n            t = t + 1\nassert t == 11\n").unwrap();
}

#[test]
fn for_over_range_and_list() {
    run("for i in range(3):\n    print(i)\nfor x in [1, 2]:\n    print(x)\n")
        .unwrap();
}

#[test]
fn if_elif_else() {
    run("x = 5\nif x > 10:\n    print(1)\nelif x == 5:\n    print(2)\nelse:\n    print(3)\n")
        .unwrap();
}

#[test]
fn seq_block_runs() {
    run("seq:\n    print(1)\n    print(2)\n").unwrap();
}

#[test]
fn unknown_name_errors() {
    let e = run("print(inconnu)\n").unwrap_err();
    assert!(e.contains("inconnu"));
}

#[test]
fn division_by_zero_errors() {
    assert!(run("x = 1 / 0\n").unwrap_err().contains("zéro"));
}

#[test]
fn wrong_arg_count_errors() {
    let e = run("def f(a): return a\nf(1, 2)\n").unwrap_err();
    // Format M1.9 : intervalle requis..max (défauts possibles)
    assert!(e.contains("attend 1..1 args"));
}

#[test]
fn type_error_on_add_int_str() {
    assert!(run("x = 1 + \"a\"\n").unwrap_err().contains("invalide"));
}

#[test]
fn builtins_work() {
    run("print(len([1,2,3]), abs(-2), str(9), int(4.7), type(1))\n").unwrap();
}

/// T4 — `n_sum` (réduction multi-pass GPU si device ; palier CPU
/// sinon) : Int si tout entier, Float sinon, erreur sur non-num.
#[test]
fn tensor_n_sum() {
    run("rassert(n_sum([[1,2],[3,4]]) == 10, \"sum int\")\n\
         rassert(n_sum([1.5, 2.5]) == 4.0, \"sum float\")\n\
         rassert(n_sum(n_tensor([2, 3], 4)) == 24, \"sum tensor\")\n\
         rassert(n_sum([]) == 0, \"sum vide\")\n\
         rassert(n_add([[1,2],[3,4]], [[10,20],[30,40]]) == [[11.0,22.0],[33.0,44.0]], \"ew\")\n")
        .unwrap();
    match run("print(n_sum([\"x\"]))\n") {
        Err(_) => {}
        Ok(()) => panic!("n_sum non-numérique doit échouer"),
    }
}

/// T4c — opt-in f32 : arrondi `f64→f32→f64` par case (parité
/// GPU/CPU documentée) ; T4b — `n_*_async` + `n_await` : jeton
/// Int puis valeur (palier CPU = calcul immédiat).
#[test]
fn tensor_f32_and_async() {
    // 0.1+0.3 : f64 ≈ 0.4, f32 = 0.4000000059604645 (bits exacts).
    run("rassert(n_add32([0.1,0.2],[0.3,0.4]) == [0.4000000059604645,0.6000000238418579], \"add32\")\n\
         rassert(n_mul32([1.5],[2.0]) == [3.0], \"mul32\")\n\
         rassert(n_sum32([[1,2],[3,4]]) == 10.0, \"sum32\")\n\
         rassert(type(n_add32([1.0],[1.0])[0]) == \"float\", \"type32\")\n\
         h = n_add_async([[1,2]], [[3,4]])\n\
         rassert(type(h) == \"int\", \"jeton int\")\n\
         rassert(n_await(h) == [[4.0,6.0]], \"await add\")\n\
         h2 = n_mul_async([2.0,3.0], [4.0,5.0])\n\
         rassert(n_await(h2) == [8.0,15.0], \"await mul\")\n")
        .unwrap();
    for bad in ["print(n_await(999))", "print(n_await(n_add_async([1],[1]))\nprint(n_await(0))"] {
        if run(bad).is_ok() {
            panic!("{bad} doit échouer (jeton inconnu/consommé)");
        }
    }
}

/// C6 — TCO : `return f(args)` vers la fn courante reboucle sans
/// empiler (garde à 5000). 20000 > 5000 → seul le trampoline passe.
#[test]
fn tco_deep_self_recursion() {
    run("def loop(n, acc):\n    if n == 0:\n        return acc\n    return loop(n - 1, acc + n)\nassert loop(20000, 0) == 200010000\n").unwrap();
    // terminal dans while / for / try-finally aussi
    run("def w(n):\n    while n > 0:\n        return w(n - 1)\n    return 7\nassert w(20000) == 7\n").unwrap();
    run("def t(n):\n    try:\n        if n == 0:\n            return 3\n        return t(n - 1)\n    finally:\n        pass\nassert t(20000) == 3\n").unwrap();
    // def imbriqué (closure BoundFn) : même trampoline
    run("def outer():\n    def inner(n, acc):\n        if n == 0:\n            return acc\n        return inner(n - 1, acc + 1)\n    return inner(20000, 0)\nassert outer() == 20000\n").unwrap();
}

/// Régression VM — peephole : `v = a if c else b` dont le `Store`
/// final était cible du `Jmp` de la branche then. `SBin2+Store`
/// fusionné en `SBin2St` à cette position → le saut atterrissait
/// sur la fusion (v - r) au lieu du Store : la branche then
/// exécutait l'opération du else. Désormais aucune cible de saut
/// n'est absorbée en milieu de fenêtre.
#[test]
fn vm_ternary_jump_target_not_fused() {
    juv_eval::set_vm(true);
    let r = run(
        "def f(n):\n    n * 10\n\
         def ex(p):\n    \
         mut v = f(p)\n    \
         mut i = 0\n    \
         while i < 2:\n        \
         op = \"+\"\n        \
         r = f(i + 1)\n        \
         v = v + r if op == \"+\" else v - r\n        \
         i = i + 1\n    \
         v\n\
         assert ex(1.0) == 40.0\n",
    );
    juv_eval::set_vm(false);
    r.unwrap();
}

/// Non-terminal reste borné par la garde de pile (pas de TCO).
#[test]
fn non_tail_recursion_still_guarded() {
    let e = run("def f(n):\n    if n == 0:\n        return 0\n    return 1 + f(n - 1)\nf(20000)\n")
        .unwrap_err();
    assert!(e.contains("profonde"));
}

/// M6 — contrats `requires:`/`ensures:` + état persistant `state:`.
#[test]
fn contracts_and_state() {
    // requires vérifié sur les args à l'entrée, chaque appel
    run("def d(a, b):\n    requires: b != 0\n    return a / b\nassert d(10, 2) == 5.0\n").unwrap();
    let e = run("def d(a, b):\n    requires: b != 0\n    return a / b\nd(1, 0)\n").unwrap_err();
    assert!(e.contains("requires") && e.contains("d"), "erreur: {e}");
    // ensures avec `result` lié au retour
    run("def p(x):\n    ensures: result > 0\n    return x\nassert p(3) == 3\n").unwrap();
    let e = run("def p(x):\n    ensures: result > 0\n    return x\np(-1)\n").unwrap_err();
    assert!(e.contains("ensures") && e.contains("p"), "erreur: {e}");
    // forme bloc multi-lignes
    run("def f(x):\n    requires:\n        x > 0\n        x < 10\n    return x\nassert f(5) == 5\n").unwrap();
    // hors def → erreur propre
    assert!(run("requires: true\n").unwrap_err().contains("def"));
    // state : liaisons persistantes entre appels
    run("def c():\n    state:\n        n = 0\n    n = n + 1\n    return n\nassert c() == 1\nassert c() == 2\nassert c() == 3\n").unwrap();
    // state + mutation de liste partagée
    run("def acc(x):\n    state:\n        total = 0\n    total = total + x\n    return total\nassert acc(10) == 10\nassert acc(5) == 15\n").unwrap();
    // requires voit les params + state
    run("def take():\n    state:\n        left = 2\n    requires: left > 0\n    left = left - 1\n    return left\nassert take() == 1\nassert take() == 0\n").unwrap();
}
