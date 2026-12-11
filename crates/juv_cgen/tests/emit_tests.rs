//! Émission C — sous-ensemble numérique v1 (sans compilateur requis).
//! ABI universelle int64_t : Float voyage en bit-patterns.

use juv_cgen::{emit_fn, Sigs, Ty};
use juv_gsp::{lower_module, Graph, NodeKind};
use juv_syntax::parse_source;
use std::collections::BTreeMap;

/// Émet le premier FnDef du programme avec des params `ptys`.
/// La fn est connue d'elle-même (récursion directe autorisée).
fn emit(src: &str, ptys: &[Ty]) -> Option<(String, Ty)> {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    for i in 0..g.len() {
        if let NodeKind::FnDef { name, params, body, .. } = g.kind(i as u32) {
            let sigs: Sigs = BTreeMap::from([(
                name.clone(),
                (ptys.to_vec(), Ty::Int),
            )]);
            return emit_fn(&g, name, params, ptys, body, &sigs);
        }
    }
    panic!("pas de FnDef dans le graphe");
}

#[test]
fn emits_fib_recursion() {
    let (c, ret) = emit(
        "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\n",
        &[Ty::Int],
    )
    .unwrap_or_else(|| panic!("fib devrait émettre"));
    assert_eq!(ret, Ty::Int);
    // Fn auto-récursive : impl renommée + garde à l'entrée +
    // auto-appels directs + wrapper relais externe.
    assert!(c.contains("static int64_t juvimpl_fib(int64_t n)"));
    assert!(c.contains("if ((n < 2LL))"));
    assert!(c.contains("juvimpl_fib((n - 1LL)) + juvimpl_fib((n - 2LL))"));
    assert!(c.contains("++juv_d>5000"));
    assert!(c.contains("int64_t juv_fib(int64_t n){return juvimpl_fib(n);}"));
}

#[test]
fn emits_while_and_for_range() {
    let (c, _) = emit(
        "def f(n):\n    mut t = 0\n    for i in range(1, n):\n        t += i\n    while t > 10:\n        t = t // 2\n    return t\n",
        &[Ty::Int],
    )
    .unwrap();
    assert!(c.contains("int64_t t;"));
    assert!(c.contains("for (int64_t __p_i"));
    assert!(c.contains("while ((t > 10LL))"));
    assert!(c.contains("juv_fdiv"));
}

/// `n / 2` : ret Float inféré (int/int → float en Juv) — prologue
/// bit-patterns et retour `juv_d2i`.
#[test]
fn division_infers_float_return() {
    let (c, ret) = emit("def f(n):\n    return n / 2\n", &[Ty::Int]).unwrap();
    assert_eq!(ret, Ty::Float);
    assert!(c.contains("((double)n / 2LL)"));
    assert!(c.contains("return juv_d2i"));
}

/// Param float → `int64_t _x` + `double x = juv_i2d(_x)` ; retour Float.
#[test]
fn float_param_and_return() {
    let (c, ret) =
        emit("def sq(x):\n    return x * x + 0.5\n", &[Ty::Float]).unwrap();
    assert_eq!(ret, Ty::Float);
    assert!(c.contains("int64_t _x"));
    assert!(c.contains("double x = juv_i2d(_x)"));
}

/// Signature mixte int+float : Int promu dans l'arithmétique.
#[test]
fn mixed_int_float_sig() {
    let (c, ret) =
        emit("def add(a, b):\n    return a + b\n", &[Ty::Int, Ty::Float])
            .unwrap();
    assert_eq!(ret, Ty::Float);
    assert!(c.contains("int64_t a, int64_t _b"));
    assert!(c.contains("double b = juv_i2d(_b)"));
}

/// Comparaisons → Bool (0/1).
#[test]
fn bool_return() {
    let (_, ret) = emit("def pos(x):\n    return x > 0\n", &[Ty::Int]).unwrap();
    assert_eq!(ret, Ty::Bool);
}

/// Pas de `return` final → chemin de sortie = `None` Juv ≠ 0 natif.
#[test]
fn refuses_fallthrough() {
    assert!(
        emit("def f(x):\n    if x > 0:\n        return x\n", &[Ty::Int]).is_none()
    );
}

/// Réassignation d'un autre type → refus (int puis float).
#[test]
fn refuses_type_changing_var() {
    // y lue en phase Int (`z = y + 1`) AVANT la réassignation
    // Float → promotion impossible → refus (parité affichage).
    assert!(emit(
        "def f(x):\n    mut y = x\n    z = y + 1\n    y = 1.5\n    return y\n",
        &[Ty::Int]
    )
    .is_none());
}

#[test]
fn promotes_unread_int_to_float() {
    // y jamais lue pendant sa phase Int → promotion autorisée :
    // la fn compile et retourne Float.
    assert!(emit(
        "def f(x):\n    mut y = x\n    y = 1.5\n    return y\n",
        &[Ty::Int]
    )
    .is_some());
}

#[test]
fn refuses_unsupported_constructs() {
    for src in [
        "def f(n):\n    yield n\n", // générateur → pas de C
        "def f(n):\n    try:\n        return n\n    except:\n        return 0\n",
        // dict hétérogène en retour → refus (les homogènes compilent).
        "def f(n):\n    return {1: n, \"a\": 2}\n",
        "def f(n):\n    return n ** 2\n", // pow int → refusé (précision)
    ] {
        assert!(emit(src, &[Ty::Int]).is_none(), "{src} devrait être refusé");
    }
}

/// `print(x)` sur types connus → helpers C du préambule.
#[test]
fn prints_known_types() {
    let (c, _) =
        emit("def f(n):\n    print(n)\n    return n\n", &[Ty::Int])
            .unwrap();
    assert!(c.contains("juv_pint("));
}

/// `xs[i]` et `len(xs)` sur `list<int>` — buffer `[err|len|cap|data]`.
#[test]
fn list_index_and_len() {
    let (c, ret) = emit(
        "def get(xs, i):\n    return xs[i]\n",
        &[Ty::ListI, Ty::Int],
    )
    .unwrap();
    assert_eq!(ret, Ty::Int);
    assert!(c.contains("((int64_t*)(xs))[3+("));

    let (c, ret) =
        emit("def n(xs):\n    return len(xs)\n", &[Ty::ListI]).unwrap();
    assert_eq!(ret, Ty::Int);
    assert!(c.contains("(((int64_t*)(xs))[1])"));
}

/// `for x in xs` — itération sur `list<int>`/`<float>`.
#[test]
fn list_for_loop() {
    let (c, ret) = emit(
        "def smax(xs):\n    mut m = xs[0]\n    for x in xs:\n        if x > m:\n            m = x\n    return m\n",
        &[Ty::ListI],
    )
    .unwrap();
    assert_eq!(ret, Ty::Int);
    assert!(c.contains("for (int64_t __i_x"));
    assert!(c.contains("((int64_t*)(xs))[3+__i_x]"));

    let (c, ret) = emit(
        "def fsum(xs):\n    mut t = 0.0\n    for x in xs:\n        t += x\n    return t\n",
        &[Ty::ListF],
    )
    .unwrap();
    assert_eq!(ret, Ty::Float);
    assert!(c.contains("((double*)((xs)+3))[__i_x]"));
}

/// Mutation native : `xs[i]=v` borné (index négatif ajusté,
/// hors-limites → err=1) et `xs.push(v)` (cap → err=2).
#[test]
fn list_mutation_emits() {
    let (c, _) = emit(
        "def bump(xs):\n    xs[0] = 9\n    xs[-1] = 8\n    xs.push(7)\n    return 0\n",
        &[Ty::ListI],
    )
    .unwrap();
    assert!(c.contains("=1; return 0"), "{c}"); // garde index
    assert!(c.contains("=2; return 0"), "{c}"); // garde capacité
    assert!(c.contains("[1]++"), "{c}"); // push incrémente len
    // `def g(xs): for x in xs: xs.push(x)` — mutation en boucle.
    let (c, _) = emit(
        "def g(xs):\n    for x in xs:\n        xs.push(x)\n    return 0\n",
        &[Ty::ListI],
    )
    .unwrap();
    assert!(c.contains("[1]++"), "{c}");
}

/// Listes refusées : littéral à élément liste, indexation d'un
/// scalaire, liste dans l'arithmétique, `for` sur un int.
#[test]
fn refuses_unsupported_list_ops() {
    for (src, ptys) in [
        ("def f(xs):\n    return [xs]\n", vec![Ty::ListI]),
        ("def f(xs):\n    return xs[0] + 1\n", vec![Ty::Int]),
        ("def f(xs):\n    return xs + 1\n", vec![Ty::ListI]),
        ("def f(n):\n    for x in n:\n        return x\n    return 0\n", vec![Ty::Int]),
    ] {
        assert!(
            emit(src, &ptys).is_none(),
            "{src} devrait être refusé"
        );
    }
}

/// Retours de liste : passthrough buffer + littéral → `juv_rb`.
#[test]
fn emits_list_returns() {
    let (c, ret) = emit("def f(xs):\n    return xs\n", &[Ty::ListI]).unwrap();
    assert!(ret == Ty::ListI && c.contains("return xs;"), "{c}");
    let (c, ret) =
        emit("def f(a):\n    return [a, a + 1]\n", &[Ty::Int]).unwrap();
    assert!(ret == Ty::ListI, "{c}");
    assert!(c.contains("juv_rb[1]=2"), "{c}");
    assert!(c.contains("return (int64_t)juv_rb;"), "{c}");
}

/// Appels croisés : les kinds du callee consomment les args.
#[test]
fn calls_convert_arg_kinds() {
    let m = parse_source(
        "def g(x):\n    return x * 2\ndef f(n):\n    return g(n) + 1\n",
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
    let empty = Sigs::new();
    assert!(emit_fn(&g, "f", &params, &[Ty::Int], &body, &empty).is_none());
    // g : int→int → appel direct
    let sigs: Sigs = BTreeMap::from([(
        "g".to_string(),
        (vec![Ty::Int], Ty::Int),
    )]);
    let (c, _) =
        emit_fn(&g, "f", &params, &[Ty::Int], &body, &sigs).unwrap();
    assert!(c.contains("juv_g(n)"));
    // g : float→float → arg int converti en bits
    let sigs: Sigs = BTreeMap::from([(
        "g".to_string(),
        (vec![Ty::Float], Ty::Float),
    )]);
    let (c, ret) =
        emit_fn(&g, "f", &params, &[Ty::Int], &body, &sigs).unwrap();
    assert_eq!(ret, Ty::Float); // float + int → float
    assert!(c.contains("juv_d2i((double)(n))"));
    assert!(c.contains("juv_i2d(juv_g("));
}

/// `str` natif : param `char*`, `==` strcmp, `len` → `juv_ulen`,
/// retour littéral/var.
#[test]
fn emits_str_native() {
    let (c, ret) =
        emit("def f(s):\n    if s == \"yo\":\n        return \"YO\"\n    return s\n", &[Ty::CStr])
            .unwrap();
    assert!(ret == Ty::CStr, "{c}");
    assert!(c.contains("strcmp("), "{c}");
    assert!(c.contains("return (int64_t)\"YO\""), "{c}");
    assert!(c.contains("return (int64_t)s"), "{c}");
    let (c, ret) = emit("def f(s):\n    return len(s)\n", &[Ty::CStr]).unwrap();
    assert!(ret == Ty::Int && c.contains("juv_ulen"), "{c}");
}

/// Arité >8 : signature tableau `f(int64_t* a)`, params `a[i]`.
#[test]
fn emits_arity_over_8() {
    let src = "def f(a,b,c,d,e,f,g,h,i,j):\n    return a + j\n";
    let (c, _) = emit(src, &[Ty::Int; 10]).unwrap();
    assert!(c.contains("(int64_t* a)"), "{c}");
    assert!(c.contains("int64_t a = a[0];") && c.contains("a[9];"), "{c}");
}
