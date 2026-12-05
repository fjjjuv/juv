//! Tests unitaires du parser (priorités, blocs, def).

use juv_syntax::ast::{BinOp, ExprKind, StmtKind};
use juv_syntax::parse_source;

#[test]
fn precedence_mul_over_add() {
    let m = parse_source("x = 1 + 2 * 3\n").unwrap();
    let StmtKind::Assign { value, .. } = &m.stmts[0].kind else {
        panic!("assign attendu")
    };
    // doit être 1 + (2*3) : Add à la racine
    let ExprKind::Binary { op: BinOp::Add, rhs, .. } = &value.kind else {
        panic!("Add attendu à la racine")
    };
    assert!(matches!(rhs.kind, ExprKind::Binary { op: BinOp::Mul, .. }));
}

#[test]
fn fn_def_with_body() {
    let m = parse_source("def f(a, b):\n    return a + b\n").unwrap();
    let StmtKind::FnDef { name, params, body, .. } = &m.stmts[0].kind else {
        panic!("FnDef attendu")
    };
    assert_eq!(name, "f");
    assert_eq!(params, &["a", "b"]);
    assert_eq!(body.len(), 1);
}

#[test]
fn if_elif_else() {
    let src = "if x:\n    y = 1\nelif z:\n    y = 2\nelse:\n    y = 3\n";
    let m = parse_source(src).unwrap();
    let StmtKind::If { arms, else_ } = &m.stmts[0].kind else {
        panic!("If attendu")
    };
    assert_eq!(arms.len(), 2);
    assert!(else_.is_some());
}

#[test]
fn inline_body() {
    let m = parse_source("def f(): return 42\n").unwrap();
    assert!(matches!(m.stmts[0].kind, StmtKind::FnDef { .. }));
}

#[test]
fn mut_assign_and_seq() {
    let m = parse_source("mut x = 0\nseq:\n    x = 1\n").unwrap();
    assert!(matches!(
        m.stmts[0].kind,
        StmtKind::Assign { mutable: true, .. }
    ));
    assert!(matches!(m.stmts[1].kind, StmtKind::Seq { .. }));
}

#[test]
fn for_in_range() {
    let m = parse_source("for i in range(3):\n    print(i)\n").unwrap();
    assert!(matches!(m.stmts[0].kind, StmtKind::For { .. }));
}

#[test]
fn syntax_error_has_line() {
    let e = parse_source("def :\n").unwrap_err();
    assert_eq!(e.span.line, 1);
}

/// `foreign "lib": f(a, b) -> ty` — une ligne par déclaration (B8).
#[test]
fn foreign_decl() {
    let m = parse_source(
        "foreign \"m.dll\": f(a, b) -> int\nforeign \"m.dll\": g()\n",
    )
    .unwrap();
    let StmtKind::Foreign { lib, name, params, ret } = &m.stmts[0].kind
    else {
        panic!("Foreign attendu : {:?}", m.stmts[0]);
    };
    assert_eq!((lib.as_str(), name.as_str(), params.len()), ("m.dll", "f", 2));
    assert_eq!(ret.as_deref(), Some("int"));
    let StmtKind::Foreign { ret, .. } = &m.stmts[1].kind else {
        panic!("Foreign attendu");
    };
    assert!(ret.is_none());
    // Erreurs propres
    assert!(parse_source("foreign 5: f(a)\n").is_err());
    assert!(parse_source("foreign \"m\": f(a) -> bogus!\n").is_err());
}

/// M6 — `requires:`/`ensures:`/`state:` blocs contextuels (dans def,
/// inline ou indenté) — `x: ty` annotation intacte ailleurs.
#[test]
fn contract_and_state_blocks() {
    let m = parse_source(
        "def f(x):\n    requires: x > 0\n    ensures:\n        result > 0\n    state:\n        n = 0\n    return x\n",
    )
    .unwrap();
    let StmtKind::FnDef { body, .. } = &m.stmts[0].kind else {
        panic!("FnDef attendu : {:?}", m.stmts[0]);
    };
    assert!(matches!(body[0].kind, StmtKind::Requires { .. }));
    assert!(matches!(body[1].kind, StmtKind::Ensures { .. }));
    assert!(matches!(body[2].kind, StmtKind::State { .. }));
    // `x: int = v` reste une annotation (pas hijackée)
    let m2 = parse_source("x: int = 5\n").unwrap();
    assert!(matches!(m2.stmts[0].kind, StmtKind::Assign { .. }));
}
