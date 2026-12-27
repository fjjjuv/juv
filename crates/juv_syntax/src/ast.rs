//! Juv AST — produced by the parser, consumed by the lowering
//! to the GSP.

use crate::Span;

/// A source file = a sequence of statements.
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub stmts: Vec<Stmt>,
}

/// Statement with its position.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// `def f(a, b=10, *rest, **kw):` + block — params with optional
    /// defaults; `star` collects the remaining positionals, `kw`
    /// the extra kwargs into a dict.
    /// `decorators`: `@d` before the def — f = d(f), closest first.
    FnDef {
        name: String,
        params: Vec<String>,
        defaults: Vec<Option<Expr>>,
        star: Option<String>,
        kw: Option<String>,
        decorators: Vec<Expr>,
        body: Vec<Stmt>,
    },
    /// `return expr`
    Return(Expr),
    /// `x = expr` or `mut x = expr`
    Assign { name: String, mutable: bool, value: Expr },
    /// `l[i] = expr`
    IndexAssign { target: Expr, index: Expr, value: Expr },
    /// `if cond:` elif/else blocks
    If { arms: Vec<(Expr, Vec<Stmt>)>, else_: Option<Vec<Stmt>> },
    /// `while cond:` block (`else:` if no break — Python)
    While { cond: Expr, body: Vec<Stmt>, else_: Option<Vec<Stmt>> },
    /// `for x in expr:` / `for i, x in expr:` (unpacking, same else)
    For { vars: Vec<String>, iter: Expr, body: Vec<Stmt>, else_: Option<Vec<Stmt>> },
    /// `a, b = expr` — list unpacking
    Unpack { names: Vec<String>, value: Expr },
    /// `a = b = v` — chained assignment (same value to all)
    MultiAssign { names: Vec<String>, mutable: bool, value: Expr },
    /// `seq:` block — forces sequential execution of statements
    Seq { body: Vec<Stmt> },
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `assert cond` / `assert cond, "msg"`
    Assert { cond: Expr, msg: Option<Expr> },
    /// `pass` — empty statement (block body placeholder)
    Pass,
    /// `try: body except...: handler finally: always`
    Try {
        body: Vec<Stmt>,
        excepts: Vec<ExceptClause>,
        finally_: Option<Vec<Stmt>>,
    },
    /// `raise expr` — raises an error (message = displayed value)
    Raise(Expr),
    /// `yield e` — produces a value (eager generator: the fn
    /// returns the list of yielded values).
    Yield(Expr),
    /// `import "lib.juv"` / `import "lib.juv" as name` — loads and
    /// binds a module (module value reachable via its alias or stem).
    Import { path: String, alias: Option<String> },
    /// `from "lib.juv" import a, b` — binds module members
    /// directly into the current scope.
    FromImport { path: String, names: Vec<String> },
    /// `class C [(Base)]:` block — methods + class attributes
    Class { name: String, base: Option<Expr>, decorators: Vec<Expr>, body: Vec<Stmt> },
    /// `obj.x = expr` — object field assignment
    AttrAssign { obj: Expr, name: String, value: Expr },
    /// `global a, b` — following assignments go to module scope
    Global(Vec<String>),
    /// `nonlocal a, b` — declares names bound in the enclosing fn
    /// scope (validation marker: writes already walk the chain).
    Nonlocal(Vec<String>),
    /// `with expr [as name]:` — calls `enter()`/`exit(err)` on the
    /// value (dunder protocol); exit receives any error and can
    /// swallow it by returning truthy (like Python __exit__).
    With {
        expr: Expr,
        name: Option<String>,
        body: Vec<Stmt>,
    },
    /// `match e: case pat [if c]: body` — the pattern is an Expr:
    /// `_` = wildcard, `x` = capture, `[p, ..]` = destructuring,
    /// anything else = literal equality.
    Match {
        subject: Expr,
        arms: Vec<(Expr, Option<Expr>, Vec<Stmt>)>,
    },
    /// `foreign "lib": name(params) [-> ty]` — binds a C symbol
    /// from a shared library (FFI B8). `ret`: annotation `int` /
    /// `float` / `bool` / `str` / `none`; absent = `none`.
    Foreign {
        lib: String,
        name: String,
        params: Vec<String>,
        ret: Option<String>,
    },
    /// `foreign "lib": struct Point(x: int, y: float)` — declares
    /// a C struct layout: `name: ty` fields (int/float/str/
    /// bool). By-pointer passing: a Juv dict `{x:…, y:…}` is
    /// marshalled into an `i64*` buffer in field order; `-> Point`
    /// reads the returned pointer as a Dict. (FFI B8 cont.)
    ForeignStruct {
        lib: String,
        name: String,
        fields: Vec<(String, String)>,
    },
    /// `requires:` block at the top of a `def` — preconditions (M6):
    /// each statement is evaluated after params are bound;
    /// a non-truthy result = contract violation.
    Requires { body: Vec<Stmt> },
    /// `ensures:` block inside a `def` — postconditions: evaluated
    /// after the body with `result` bound to the return value.
    Ensures { body: Vec<Stmt> },
    /// `state:` block inside a `def` — bindings persisting across
    /// calls (per-function env, initialized on first call).
    State { body: Vec<Stmt> },
    /// `del x` / `del d[k]` / `del xs[i]` — removes a binding or
    /// a container slot (comma-separated targets allowed).
    Del { targets: Vec<Expr> },
    /// Expression statement (e.g. a `print(x)` call)
    Expr(Expr),
}

/// `except [TypeExpr] [as name]: body` — absent ty = catch-all.
/// A lone non-class ident (`except e:`) = catch-all binding
/// (M1 compat: e receives the message/payload).
#[derive(Debug, Clone, PartialEq)]
pub struct ExceptClause {
    pub ty: Option<Expr>,
    pub name: Option<String>,
    pub body: Vec<Stmt>,
}

/// Expression with position.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    NoneLit,
    Ident(String),
    /// `f(a, b)` — args may contain `Spread(e)` / `Kwarg{name,e}`
    Call { func: Box<Expr>, args: Vec<Expr> },
    /// `*l` in an argument list — spreads the iterable
    Spread(Box<Expr>),
    /// `x = e` in an argument list — named argument
    Kwarg { name: String, value: Box<Expr> },
    /// `**d` in an argument list — spreads a dict into kwargs
    KwSpread(Box<Expr>),
    /// `a + b` etc. (binary)
    Binary { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr> },
    /// `not x`, `-x`
    Unary { op: UnOp, operand: Box<Expr> },
    /// `[a, b, c]`
    List(Vec<Expr>),
    /// `{k: v, ...}` — dict literal (keys: int/str/bool)
    DictLit(Vec<(Expr, Expr)>),
    /// `[expr for vars in iter if cond]` — list comprehension
    ListComp {
        expr: Box<Expr>,
        vars: Vec<String>,
        iter: Box<Expr>,
        cond: Option<Box<Expr>>,
    },
    /// `{k: v for vars in iter if cond}` — dict comprehension
    /// `{e, ...}` — set literal (`{}` stays the empty dict)
    SetLit(Vec<Expr>),
    /// `{e for vars in it if c}` — set comprehension
    SetComp {
        expr: Box<Expr>,
        vars: Vec<String>,
        iter: Box<Expr>,
        cond: Option<Box<Expr>>,
    },
    DictComp {
        k: Box<Expr>,
        v: Box<Expr>,
        vars: Vec<String>,
        iter: Box<Expr>,
        cond: Option<Box<Expr>>,
    },
    /// `a if c else b` — ternary expression
    Ternary {
        cond: Box<Expr>,
        then: Box<Expr>,
        else_: Box<Expr>,
    },
    /// `a < b < c < ...` — chained comparisons (single eval of
    /// the middle)
    CmpChain { first: Box<Expr>, ops: Vec<(BinOp, Expr)> },
    /// `lambda params: expr` — closure capturing its environment
    Lambda { params: Vec<String>, body: Box<Expr> },
    /// `e.name` — member access (module: `lib.f`)
    Attr { obj: Box<Expr>, name: String },
    /// `e.name(args)` — member call: desugared method `name(e, args)`
    /// or, if `e` is a module, member call `name(args)`.
    MethodCall { obj: Box<Expr>, name: String, args: Vec<Expr> },
    /// `l[i]` — indexing (negatives allowed)
    Index { obj: Box<Expr>, index: Box<Expr> },
    /// `l[a:b:step]` — slicing (optional bounds, negatives OK)
    Slice {
        obj: Box<Expr>,
        lo: Option<Box<Expr>>,
        hi: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    /// `f"..."` — parts: Str literal or expression to interpolate
    FStr(Vec<FPart>),
    /// `expr?` — optional: propagates none
    Try(Box<Expr>),
}

/// A piece of an f-string: raw text or expression.
#[derive(Debug, Clone, PartialEq)]
pub enum FPart {
    Lit(String),
    Expr(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod,
    Eq, Ne, Lt, Gt, Le, Ge,
    And, Or,
    Pow,        // **  (right-associative)
    FloorDiv,   // //
    In,         // `x in container`
    Is,         // `x is y` — identity
    IsNot,      // `x is not y`
    NotIn,      // `x not in y`
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

/// The GSP stores operators as u8; TryFrom allows decoding.
impl TryFrom<u8> for BinOp {
    type Error = ();
    fn try_from(v: u8) -> Result<Self, ()> {
        use BinOp::*;
        Ok(match v {
            0 => Add, 1 => Sub, 2 => Mul, 3 => Div, 4 => Mod,
            5 => Eq, 6 => Ne, 7 => Lt, 8 => Gt, 9 => Le, 10 => Ge,
            11 => And, 12 => Or, 13 => Pow, 14 => FloorDiv, 15 => In,
            16 => Is, 17 => IsNot, 18 => NotIn,
            _ => return Err(()),
        })
    }
}

impl TryFrom<u8> for UnOp {
    type Error = ();
    fn try_from(v: u8) -> Result<Self, ()> {
        Ok(match v {
            0 => UnOp::Neg,
            1 => UnOp::Not,
            _ => return Err(()),
        })
    }
}

impl Stmt {
    pub fn new(kind: StmtKind, span: Span) -> Self {
        Self { kind, span }
    }
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }
}
