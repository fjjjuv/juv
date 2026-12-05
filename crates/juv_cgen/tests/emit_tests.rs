//! Émission C — sous-ensemble v0 (sans compilateur requis).

use juv_cgen::emit_fn;
use juv_gsp::{lower_module, Graph, NodeKind};
use juv_syntax::parse_source;

/// Émet le code du premier FnDef du programme Juv (`None` = refusé).
/// La fn est connue d'elle-même (récursion directe autorisée).
fn emit(src: &str) -> Option<String> {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    for i in 0..g.len() {
        if let NodeKind::FnDef { name, params, body, .. } = g.kind(i as u32) {
            return emit_fn(&g, name, params, body, &|n| n == name.as_str());
        }
    }
    panic!("pas de FnDef dans le graphe");
}

#[test]
fn emits_fib_recursion() {
    let c = emit("def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\n");
    let c = c.unwrap_or_else(|| panic!("fib devrait émettre"));
    assert!(c.contains("int64_t juv_fib(int64_t n)"));
    assert!(c.contains("if ((n < 2LL))"));
    assert!(c.contains("juv_fib((n - 1LL)) + juv_fib((n - 2LL))"));
}

#[test]
fn emits_while_and_for_range() {
    let c = emit(
        "def f(n):\n    mut t = 0\n    for i in range(1, n):\n        t += i\n    while t > 10:\n        t = t // 2\n    return t\n",
    );
    let c = c.unwrap();
    assert!(c.contains("int64_t t = 0") || c.contains("t = 0"));
    assert!(c.contains("for (int64_t __p_i"));
    assert!(c.contains("while ((t > 10LL))"));
    assert!(c.contains("juv_fdiv"));
}

#[test]
fn refuses_unsupported_constructs() {
    // `print` (builtin non compilé), `/` (float), `try`, str
    for src in [
        "def f(n):\n    print(n)\n",
        "def f(n):\n    return n / 2\n",
        "def f(n):\n    try:\n        return n\n    except:\n        return 0\n",
        "def f(n):\n    return \"x\"\n",
        "def f(n):\n    return [n, n]\n",
    ] {
        assert!(emit(src).is_none(), "{src} devrait être refusé");
    }
}

#[test]
fn calls_only_known_fns() {
    // appel vers une fn inconnue → refus ; connue → accepté
    let m = parse_source(
        "def g(n):\n    return n * 2\ndef f(n):\n    return g(n) + 1\n",
    )
    .unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    let mut fdef = None;
    for i in 0..g.len() {
        if let NodeKind::FnDef { name, params, body, .. } = g.kind(i as u32) {
            if name == "f" {
                fdef = Some((params.clone(), body.clone()));
            }
        }
    }
    let (params, body) = fdef.unwrap();
    assert!(emit_fn(&g, "f", &params, &body, &|_| false).is_none());
    let c = emit_fn(&g, "f", &params, &body, &|n| n == "g").unwrap();
    assert!(c.contains("juv_g(n)"));
}
