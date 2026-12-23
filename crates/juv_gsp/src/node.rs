//! GSP nodes. A NodeId = index into the store; two structurally
//! identical nodes share the same NodeId (hash-consing).

/// Node identifier = position in the graph store.
pub type NodeId = u32;

/// Source position of a node: file index (into `Graph::files`),
/// line and column — all 1-based, 0 = unknown (persisted graphs
/// keep only the line).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Loc {
    pub file: u32,
    pub line: u32,
    pub col: u32,
}

impl Loc {
    pub fn new(file: u32, line: u32, col: u32) -> Self {
        Self { file, line, col }
    }

    /// Line-only position (persisted nodes, internal exprs).
    pub fn line(line: u32) -> Self {
        Self { file: 0, line, col: 0 }
    }
}

/// A semantic node of the program.
///
/// All children are NodeIds: the graph is a flat DAG in a Vec,
/// making it compact, cache-friendly and serializable.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NodeKind {
    // ---- Expressions ----
    Int(i64),
    Float(u64),     // f64 as bits (Eq+Hash required)
    Str(String),
    Bool(bool),
    NoneLit,
    Ident(String),
    Call { func: NodeId, args: Vec<NodeId> },
    Binary { op: u8, lhs: NodeId, rhs: NodeId },
    Unary { op: u8, operand: NodeId },
    List(Vec<NodeId>),
    /// `l[i]` — indexing
    Index { obj: NodeId, index: NodeId },
    /// `l[a:b:step]` — slicing (optional bounds)
    Slice {
        obj: NodeId,
        lo: Option<NodeId>,
        hi: Option<NodeId>,
        step: Option<NodeId>,
    },
    /// `f"..."` — parts: Str (lit) nodes or expressions
    FStr(Vec<NodeId>),
    /// `{k: v}` — dict literal: (key, value) pairs
    Dict(Vec<(NodeId, NodeId)>),
    /// `{e, ...}` — set literal
    Set(Vec<NodeId>),
    /// `{e for vars in it if c}` — set comprehension
    SComp { expr: NodeId, vars: Vec<String>, iter: NodeId, cond: Option<NodeId> },
    /// `[e for vars in it if c]` — list comprehension
    LComp { expr: NodeId, vars: Vec<String>, iter: NodeId, cond: Option<NodeId> },
    /// `{k: v for vars in it if c}` — dict comprehension
    DComp { k: NodeId, v: NodeId, vars: Vec<String>, iter: NodeId, cond: Option<NodeId> },
    /// `a if c else b` — ternary
    Ternary { cond: NodeId, then: NodeId, else_: NodeId },
    /// `a < b < c` — chain: first + (op, rhs)*; the middle is
    /// evaluated only once (Python semantics, no double eval).
    CmpChain { first: NodeId, ops: Vec<(u8, NodeId)> },
    /// `lambda params: expr` — closure (body = one expression)
    Lambda { params: Vec<String>, body: NodeId },
    /// `e.name` — member access (module)
    Attr { obj: NodeId, name: String },
    /// `e.name(args)` — member called (module) or method sugar
    MethodCall { obj: NodeId, name: String, args: Vec<NodeId> },
    /// `e?` — if e == none: early `none` return from the function
    /// (option propagation, ~Rust `?`); else e's value.
    Propagate(NodeId),
    /// `yield e` — produces a value to the calling generator.
    Yield(NodeId),
    /// `*l` in argument position — spreads the iterable into args
    Spread(NodeId),
    /// `x = e` in argument position — named argument
    Kwarg { name: String, value: NodeId },
    /// `**d` in argument position — spreads a dict into kwargs
    KwSpread(NodeId),

    // ---- Statements ----
    /// `def f(p, q=def):` — defaults: 1:1 with params (None = required)
    FnDef { name: String, params: Vec<String>, defaults: Vec<Option<NodeId>>, star: Option<String>, kw: Option<String>, decorators: Vec<NodeId>, body: Vec<NodeId> },
    /// `global a, b` — declares names written at module scope
    Global(Vec<String>),
    /// `with expr [as name]:` — enter()/exit(err) on the value
    With { expr: NodeId, name: Option<String>, body: Vec<NodeId> },
    Return(NodeId),
    Assign { name: String, mutable: bool, value: NodeId },
    /// `l[i] = v` — indexed element mutation
    IndexAssign { target: NodeId, index: NodeId, value: NodeId },
    /// arms = list of `Arm` nodes; else_ = optional body
    If { arms: Vec<NodeId>, else_: Vec<NodeId> },
    /// One `if cond: body` arm (or elif).
    Arm { cond: NodeId, body: Vec<NodeId> },
    /// `match subject:` — arms = `MatchArm` nodes.
    Match { subject: NodeId, arms: Vec<NodeId> },
    /// `case pat [if guard]: body` — pat is an expr (Ident `_` =
    /// wildcard, other Ident = capture, List = destructuring).
    MatchArm { pat: NodeId, guard: Option<NodeId>, body: Vec<NodeId> },
    /// `while c:` (`else_` executed if no break)
    While { cond: NodeId, body: Vec<NodeId>, else_: Vec<NodeId> },
    /// `for vars in it:` (same else_ — Python semantics)
    For { vars: Vec<String>, iter: NodeId, body: Vec<NodeId>, else_: Vec<NodeId> },
    /// `a, b = v` — list unpacking
    Unpack { names: Vec<String>, value: NodeId },
    /// `a = b = v` — chained assignment
    MultiAssign { names: Vec<String>, mutable: bool, value: NodeId },
    /// `seq:` block — strictly sequential execution
    Seq { body: Vec<NodeId> },
    ExprStmt(NodeId),
    /// `assert cond` / `assert cond, msg`
    Assert { cond: NodeId, msg: Option<NodeId> },
    Break,
    Continue,
    /// `pass` — empty statement
    Pass,
    /// `try: body except...: handler finally: always` — excepts =
    /// `Xcp` nodes, empty = pure try/finally.
    Try {
        body: Vec<NodeId>,
        excepts: Vec<NodeId>,
        finally_: Vec<NodeId>,
    },
    /// `except [ty] [as name]: body` — absent ty = catch-all; a
    /// non-class ident = catch-all binding (M1 compat).
    Xcp {
        ty: Option<NodeId>,
        name: Option<String>,
        body: Vec<NodeId>,
    },
    /// `raise expr` — raises an error (value → message)
    Raise(NodeId),
    /// `import "lib.juv" [as name]` — the file was lowered into
    /// this graph by the pre-pass; evaluation binds a module.
    Import { path: String, alias: Option<String> },
    /// `from "lib.juv" import a, b` — binds module members
    FromImport { path: String, names: Vec<String> },
    /// `class C [(Base)]:` block — body executed in a dedicated env =
    /// methods + class attributes. Produces a `Value::Class`.
    Class { name: String, base: Option<NodeId>, decorators: Vec<NodeId>, body: Vec<NodeId> },
    /// `obj.x = v` — writes an object field
    AttrAssign { obj: NodeId, name: String, value: NodeId },

    /// Root of a module.
    Module(Vec<NodeId>),

    /// `foreign "lib": name(params) [-> ty]` — FFI symbol (B8):
    /// binds `name` to a native function of `lib`; `ret` = return
    /// annotation (`int`/`float`/`bool`/`str`/`none`).
    Foreign {
        lib: String,
        name: String,
        params: Vec<String>,
        ret: Option<String>,
    },

    /// `requires:` block inside a def — preconditions (M6) evaluated
    /// after params are bound; falsy = contract violation.
    /// Variants at the end of the enum — never renumber (.gspdb compat).
    Requires(Vec<NodeId>),
    /// `ensures:` block — postconditions; `result` bound to the return.
    Ensures(Vec<NodeId>),
    /// `state:` block — bindings persisting across calls (per-fn
    /// env, initialized on first call).
    State(Vec<NodeId>),
    /// `foreign "lib": struct Name(f: ty, …)` — C struct layout
    /// (`i64*` pointer FFI; fields = (name, ty) in declared order).
    ForeignStruct {
        lib: String,
        name: String,
        fields: Vec<(String, String)>,
    },
}

/// A node with metadata (source span, future: traces, proofs).
///
/// `line` is kept as its own field — the codebase reads
/// `node.line` in ~100 places; `span.line` mirrors it
/// (invariant enforced by `new`). New code should read `span`
/// for the full `file:line:col`.
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: NodeKind,
    pub line: u32,
    /// Full position: file index (into `Graph::files`) + col.
    /// `Loc.line` always equals `line`.
    pub span: Loc,
}

impl Node {
    pub fn new(kind: NodeKind, span: Loc) -> Self {
        Self { kind, line: span.line, span }
    }
}
