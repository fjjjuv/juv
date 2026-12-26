//! C emission — numeric subset v1 (no compiler required).
//! ABI universelle int64_t : Float voyage en bit-patterns.

use juv_cgen::{emit_fn, Sigs, Ty};
use juv_gsp::{lower_module, Graph, NodeKind};
use juv_syntax::parse_source;
use std::collections::BTreeMap;

/// Emits the first FnDef of the program with params `ptys`.
/// The fn knows itself (direct recursion allowed).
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
    panic!("no FnDef in the graph");
}

#[test]
fn emits_fib_recursion() {
    let (c, ret) = emit(
        "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\n",
        &[Ty::Int],
    )
    .unwrap_or_else(|| panic!("fib should emit"));
    assert_eq!(ret, Ty::Int);
    // Self-recursive fn: renamed impl + guard at entry +
    // direct self-calls + external relay wrapper.
    assert!(c.contains("static int64_t juvimpl_fib(int64_t n)"));
    assert!(c.contains("if ((n < 2LL))"));
    assert!(c.contains("juvimpl_fib((n - 1LL)) + juvimpl_fib((n - 2LL))"));
    assert!(c.contains("++juv_d>5000"));
    assert!(c.contains("int64_t juvf_fib(int64_t n){return juvimpl_fib(n);}"));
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

/// `n / 2` : inferred Float ret (int/int → float in Juv) — prologue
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

/// Mixed int+float signature: Int promoted in arithmetic.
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

/// No final `return` → exit path = Juv `None` != native 0.
#[test]
fn refuses_fallthrough() {
    assert!(
        emit("def f(x):\n    if x > 0:\n        return x\n", &[Ty::Int]).is_none()
    );
}

/// Reassignment to another type → refused (int then float).
#[test]
fn refuses_type_changing_var() {
    // y read in the Int phase (`z = y + 1`) BEFORE the reassignment
    // Float → promotion cannot → refused (display parity).
    assert!(emit(
        "def f(x):\n    mut y = x\n    z = y + 1\n    y = 1.5\n    return y\n",
        &[Ty::Int]
    )
    .is_none());
}

#[test]
fn promotes_unread_int_to_float() {
    // y never read during its Int phase → promotion allowed:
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
        "def f(n):\n    yield n\n", // generator → no C
        "def f(n):\n    try:\n        return n\n    except:\n        return 0\n",
        // heterogeneous dict in return → refused (homogeneous ones compile).
        "def f(n):\n    return {1: n, \"a\": 2}\n",
        "def f(n):\n    return n ** 2\n", // int pow → refused (precision)
    ] {
        assert!(emit(src, &[Ty::Int]).is_none(), "{src} should be refused");
    }
}

/// `print(x)` on known types → C preamble helpers.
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

/// `for x in xs` — iteration over `list<int>`/`<float>`.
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

/// Native mutation: `xs[i]=v` bounded (negative index adjusted,
/// out-of-bounds → err=1) and `xs.push(v)` (cap → err=2).
#[test]
fn list_mutation_emits() {
    let (c, _) = emit(
        "def bump(xs):\n    xs[0] = 9\n    xs[-1] = 8\n    xs.push(7)\n    return 0\n",
        &[Ty::ListI],
    )
    .unwrap();
    assert!(c.contains("=1; return 0"), "{c}"); // garde index
    assert!(c.contains("=2; return 0"), "{c}"); // capacity guard
    assert!(c.contains("[1]++"), "{c}"); // push increments len
    // `def g(xs): for x in xs: xs.push(x)` — in-loop mutation.
    let (c, _) = emit(
        "def g(xs):\n    for x in xs:\n        xs.push(x)\n    return 0\n",
        &[Ty::ListI],
    )
    .unwrap();
    assert!(c.contains("[1]++"), "{c}");
}

/// Refused lists: list-element literal, scalar indexing,
/// list in arithmetic, `for` over an int.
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
            "{src} should be refused"
        );
    }
}

/// List returns: passthrough buffer + literal → `juv_rb`.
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

/// Crossed calls: callee kinds consume the args.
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
    assert!(c.contains("juvf_g(n)"));
    // g : float→float → arg int converti en bits
    let sigs: Sigs = BTreeMap::from([(
        "g".to_string(),
        (vec![Ty::Float], Ty::Float),
    )]);
    let (c, ret) =
        emit_fn(&g, "f", &params, &[Ty::Int], &body, &sigs).unwrap();
    assert_eq!(ret, Ty::Float); // float + int → float
    assert!(c.contains("juv_d2i((double)(n))"));
    assert!(c.contains("juv_i2d(juvf_g("));
}

/// `str` natif : param `char*`, `==` strcmp, `len` → `juv_ulen`,
/// literal/var return.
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

/// Arity >8: array signature `f(int64_t* a)`, params `a[i]`.
#[test]
fn emits_arity_over_8() {
    let src = "def f(a,b,c,d,e,f,g,h,i,j):\n    return a + j\n";
    let (c, _) = emit(src, &[Ty::Int; 10]).unwrap();
    assert!(c.contains("(int64_t* a)"), "{c}");
    assert!(c.contains("int64_t a = a[0];") && c.contains("a[9];"), "{c}");
}

/// `print("lit")` — le littéral `char*` est casté avant le
/// store dans le temp `int64_t` (GCC ≥14 refuse sinon).
#[test]
fn print_cstr_arg_casts_to_i64() {
    let (c, _) = emit("def f():\n    return print(\"hi\")\n", &[]).unwrap();
    assert!(c.contains("(int64_t)(\"hi\")"), "missing cast:\n{c}");
}

/// `def main` utilisateur + module runner : deux symboles
/// distincts (`juvf_main` vs `juv_module_main`) — avant, les
/// deux émettaient `juv_main` → redefinition gcc (issue #15).
#[test]
fn def_main_no_symbol_collision() {
    let m = parse_source("def main():\n    return 0\nmain()\n").unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    let sigs: Sigs = BTreeMap::from([("main".to_string(), (vec![], Ty::Int))]);
    let (fc, _) = (0..g.len())
        .find_map(|i| {
            if let NodeKind::FnDef { name, params, body, .. } = g.kind(i as u32) {
                emit_fn(&g, name, params, &[], body, &sigs)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("def main should emit"));
    let mc = juv_cgen::emit_main(&g, g.root.unwrap(), &sigs)
        .unwrap_or_else(|| panic!("module should compile"));
    assert!(fc.contains("int64_t juvf_main("), "{fc}");
    assert!(mc.contains("int64_t juv_module_main("), "{mc}");
    assert!(!mc.contains("int64_t juvf_main("), "{mc}");
    assert!(mc.contains("juvf_main()"), "{mc}");
}
