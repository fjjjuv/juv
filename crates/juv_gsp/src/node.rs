//! Nœuds du GSP. Un NodeId = index dans le store ; deux nœuds
//! structurellement identiques partagent le même NodeId (hash-consing).

/// Identifiant de nœud = position dans le store du graphe.
pub type NodeId = u32;

/// Un nœud sémantique du programme.
///
/// Tous les enfants sont des NodeId : le graphe est un DAG plat dans un
/// Vec, ce qui le rend compact, cache-friendly et sérialisable.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NodeKind {
    // ---- Expressions ----
    Int(i64),
    Float(u64),     // f64 en bits (Eq+Hash exigés)
    Str(String),
    Bool(bool),
    NoneLit,
    Ident(String),
    Call { func: NodeId, args: Vec<NodeId> },
    Binary { op: u8, lhs: NodeId, rhs: NodeId },
    Unary { op: u8, operand: NodeId },
    List(Vec<NodeId>),
    /// `l[i]` — indexation
    Index { obj: NodeId, index: NodeId },
    /// `l[a:b:pas]` — découpe (bornes optionnelles)
    Slice {
        obj: NodeId,
        lo: Option<NodeId>,
        hi: Option<NodeId>,
        step: Option<NodeId>,
    },
    /// `f"..."` — parties : nœuds Str (lit) ou expressions
    FStr(Vec<NodeId>),
    /// `{k: v}` — littéral dict : paires (clé, valeur)
    Dict(Vec<(NodeId, NodeId)>),
    /// `{e, ...}` — littéral set
    Set(Vec<NodeId>),
    /// `{e for vars in it if c}` — compréhension set
    SComp { expr: NodeId, vars: Vec<String>, iter: NodeId, cond: Option<NodeId> },
    /// `[e for vars in it if c]` — compréhension de liste
    LComp { expr: NodeId, vars: Vec<String>, iter: NodeId, cond: Option<NodeId> },
    /// `{k: v for vars in it if c}` — compréhension de dict
    DComp { k: NodeId, v: NodeId, vars: Vec<String>, iter: NodeId, cond: Option<NodeId> },
    /// `a if c else b` — ternaire
    Ternary { cond: NodeId, then: NodeId, else_: NodeId },
    /// `a < b < c` — chaîne : first + (op, rhs)* ; le milieu n'est évalué
    /// qu'une fois (sémantique Python, pas de double éval).
    CmpChain { first: NodeId, ops: Vec<(u8, NodeId)> },
    /// `lambda params: expr` — closure (corps = une expression)
    Lambda { params: Vec<String>, body: NodeId },
    /// `e.name` — accès membre (module)
    Attr { obj: NodeId, name: String },
    /// `e.name(args)` — membre appelé (module) ou sucre méthode
    MethodCall { obj: NodeId, name: String, args: Vec<NodeId> },
    /// `e?` — si e == none : retour anticipé `none` de la fonction
    /// (propagation d'option, ~`?` de Rust) ; sinon valeur de e.
    Propagate(NodeId),
    /// `yield e` — produit une valeur vers le générateur appelant.
    Yield(NodeId),
    /// `*l` en position d'argument — éclate l'itérable en args
    Spread(NodeId),
    /// `x = e` en position d'argument — argument nommé
    Kwarg { name: String, value: NodeId },
    /// `**d` en position d'argument — éclate un dict en kwargs
    KwSpread(NodeId),

    // ---- Statements ----
    /// `def f(p, q=def):` — defaults : 1:1 avec params (None = requis)
    FnDef { name: String, params: Vec<String>, defaults: Vec<Option<NodeId>>, star: Option<String>, kw: Option<String>, decorators: Vec<NodeId>, body: Vec<NodeId> },
    /// `global a, b` — déclare des noms écrits au scope module
    Global(Vec<String>),
    /// `with expr [as name]:` — enter()/exit(err) sur la valeur
    With { expr: NodeId, name: Option<String>, body: Vec<NodeId> },
    Return(NodeId),
    Assign { name: String, mutable: bool, value: NodeId },
    /// `l[i] = v` — mutation d'élément indexé
    IndexAssign { target: NodeId, index: NodeId, value: NodeId },
    /// arms = liste de nœuds `Arm` ; else_ = corps optionnel
    If { arms: Vec<NodeId>, else_: Vec<NodeId> },
    /// Un bras `if cond: body` (ou elif).
    Arm { cond: NodeId, body: Vec<NodeId> },
    /// `match subject:` — arms = nœuds `MatchArm`.
    Match { subject: NodeId, arms: Vec<NodeId> },
    /// `case pat [if guard]: body` — pat est un expr (Ident `_` =
    /// joker, autre Ident = capture, List = déstructuration).
    MatchArm { pat: NodeId, guard: Option<NodeId>, body: Vec<NodeId> },
    /// `while c:` (`else_` exécuté si pas de break)
    While { cond: NodeId, body: Vec<NodeId>, else_: Vec<NodeId> },
    /// `for vars in it:` (else_ idem — sémantique Python)
    For { vars: Vec<String>, iter: NodeId, body: Vec<NodeId>, else_: Vec<NodeId> },
    /// `a, b = v` — dépaquetage d'une liste
    Unpack { names: Vec<String>, value: NodeId },
    /// `a = b = v` — assignation chaînée
    MultiAssign { names: Vec<String>, mutable: bool, value: NodeId },
    /// Bloc `seq:` — exécution strictement séquentielle
    Seq { body: Vec<NodeId> },
    ExprStmt(NodeId),
    /// `assert cond` / `assert cond, msg`
    Assert { cond: NodeId, msg: Option<NodeId> },
    Break,
    Continue,
    /// `pass` — statement vide
    Pass,
    /// `try: body except...: handler finally: always` — excepts =
    /// nœuds `Xcp`, vide = try/finally pur.
    Try {
        body: Vec<NodeId>,
        excepts: Vec<NodeId>,
        finally_: Vec<NodeId>,
    },
    /// `except [ty] [as name]: body` — ty absent = catch-all ; un
    /// ident non-classe = binding catch-all (compat M1).
    Xcp {
        ty: Option<NodeId>,
        name: Option<String>,
        body: Vec<NodeId>,
    },
    /// `raise expr` — lève une erreur (valeur → message)
    Raise(NodeId),
    /// `import "lib.juv" [as nom]` — le fichier a été abaissé dans ce
    /// graphe par la pré-passe ; l'évaluation lie un module.
    Import { path: String, alias: Option<String> },
    /// `from "lib.juv" import a, b` — lie des membres du module
    FromImport { path: String, names: Vec<String> },
    /// `class C [(Base)]:` bloc — corps exécuté dans un env dédié =
    /// méthodes + attributs de classe. Produit une `Value::Class`.
    Class { name: String, base: Option<NodeId>, decorators: Vec<NodeId>, body: Vec<NodeId> },
    /// `obj.x = v` — écrit un champ d'objet
    AttrAssign { obj: NodeId, name: String, value: NodeId },

    /// Racine d'un module.
    Module(Vec<NodeId>),

    /// `foreign "lib": name(params) [-> ty]` — symbole FFI (B8) :
    /// lie `name` à une fonction native de `lib` ; `ret` = annotation
    /// de retour (`int`/`float`/`bool`/`str`/`none`).
    Foreign {
        lib: String,
        name: String,
        params: Vec<String>,
        ret: Option<String>,
    },

    /// `requires:` bloc dans un def — préconditions (M6) évaluées
    /// après liaison des params ; falsy = violation de contrat.
    /// Variantes en fin d'enum — jamais renuméroter (compat .gspdb).
    Requires(Vec<NodeId>),
    /// `ensures:` bloc — postconditions ; `result` lié au retour.
    Ensures(Vec<NodeId>),
    /// `state:` bloc — liaisons persistantes entre appels (env par
    /// fn, initialisé au premier appel).
    State(Vec<NodeId>),
    /// `foreign "lib": struct Name(f: ty, …)` — layout de struct C
    /// (FFI pointeur `i64*` ; champs = (nom, ty) en ordre déclaré).
    ForeignStruct {
        lib: String,
        name: String,
        fields: Vec<(String, String)>,
    },
}

/// Un nœud avec métadonnées (span source, futur : traces, preuves).
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: NodeKind,
    pub line: u32,
}

impl Node {
    pub fn new(kind: NodeKind, line: u32) -> Self {
        Self { kind, line }
    }
}
