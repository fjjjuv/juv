//! AST Juv — produit par le parser, consommé par le lowering vers le GSP.

use crate::Span;

/// Un fichier source = une suite de statements.
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub stmts: Vec<Stmt>,
}

/// Statement avec sa position.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// `def f(a, b=10, *rest, **kw):` + bloc — params avec défauts
    /// optionnels ; `star` collecte les positionnels restants, `kw`
    /// les kwargs en trop dans un dict.
    /// `decorators` : `@d` avant le def — f = d(f), plus proche d'abord.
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
    /// `x = expr` ou `mut x = expr`
    Assign { name: String, mutable: bool, value: Expr },
    /// `l[i] = expr`
    IndexAssign { target: Expr, index: Expr, value: Expr },
    /// `if cond:` blocs elif/else
    If { arms: Vec<(Expr, Vec<Stmt>)>, else_: Option<Vec<Stmt>> },
    /// `while cond:` bloc (`else:` si pas de break — Python)
    While { cond: Expr, body: Vec<Stmt>, else_: Option<Vec<Stmt>> },
    /// `for x in expr:` / `for i, x in expr:` (dépaquetage, else idem)
    For { vars: Vec<String>, iter: Expr, body: Vec<Stmt>, else_: Option<Vec<Stmt>> },
    /// `a, b = expr` — dépaquetage d'une liste
    Unpack { names: Vec<String>, value: Expr },
    /// `a = b = v` — assignation chaînée (même valeur à tous)
    MultiAssign { names: Vec<String>, mutable: bool, value: Expr },
    /// `seq:` bloc — force l'exécution séquentielle des instructions
    Seq { body: Vec<Stmt> },
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `assert cond` / `assert cond, "msg"`
    Assert { cond: Expr, msg: Option<Expr> },
    /// `pass` — statement vide (corps de bloc placeholder)
    Pass,
    /// `try: body except...: handler finally: always`
    Try {
        body: Vec<Stmt>,
        excepts: Vec<ExceptClause>,
        finally_: Option<Vec<Stmt>>,
    },
    /// `raise expr` — lève une erreur (message = valeur affichée)
    Raise(Expr),
    /// `yield e` — produit une valeur (générateur eager : la fn
    /// retourne la liste des valeurs yields).
    Yield(Expr),
    /// `import "lib.juv"` / `import "lib.juv" as nom` — charge et lie
    /// un module (valeur module accessible par son alias ou stem).
    Import { path: String, alias: Option<String> },
    /// `from "lib.juv" import a, b` — lie des membres du module
    /// directement dans le scope courant.
    FromImport { path: String, names: Vec<String> },
    /// `class C [(Base)]:` bloc — méthodes + attributs de classe
    Class { name: String, base: Option<Expr>, decorators: Vec<Expr>, body: Vec<Stmt> },
    /// `obj.x = expr` — assignation d'un champ d'objet
    AttrAssign { obj: Expr, name: String, value: Expr },
    /// `global a, b` — les assignations suivantes vont au scope module
    Global(Vec<String>),
    /// `with expr [as name]:` — appelle `enter()`/`exit(err)` sur la
    /// valeur (protocole dunder) ; exit reçoit l'erreur éventuelle et
    /// peut l'étouffer en retournant truthy (comme __exit__ Python).
    With {
        expr: Expr,
        name: Option<String>,
        body: Vec<Stmt>,
    },
    /// `match e: case pat [if c]: body` — le pattern est une Expr :
    /// `_` = joker, `x` = capture, `[p, ..]` = déstructuration,
    /// autre = égalité littérale.
    Match {
        subject: Expr,
        arms: Vec<(Expr, Option<Expr>, Vec<Stmt>)>,
    },
    /// `foreign "lib": name(params) [-> ty]` — lie un symbole C d'une
    /// bibliothèque partagée (FFI B8). `ret` : annotation `int` /
    /// `float` / `bool` / `str` / `none` ; absent = `none`.
    Foreign {
        lib: String,
        name: String,
        params: Vec<String>,
        ret: Option<String>,
    },
    /// `foreign "lib": struct Point(x: int, y: float)` — déclare
    /// un layout de struct C : champs `nom: ty` (int/float/str/
    /// bool). Passage par pointeur : un dict Juv `{x:…, y:…}` est
    /// marshalé en buffer `i64*` dans l'ordre des champs ; `-> Point`
    /// lit le pointeur retourné en Dict. (FFI B8 suite)
    ForeignStruct {
        lib: String,
        name: String,
        fields: Vec<(String, String)>,
    },
    /// `requires:` bloc en tête d'un `def` — préconditions (M6) :
    /// chaque statement est évalué après la liaison des params ;
    /// un résultat non-truthy = violation de contrat.
    Requires { body: Vec<Stmt> },
    /// `ensures:` bloc dans un `def` — postconditions : évaluées
    /// après le corps avec `result` lié à la valeur de retour.
    Ensures { body: Vec<Stmt> },
    /// `state:` bloc dans un `def` — liaisons persistantes entre
    /// appels (env par fonction, initialisé au premier appel).
    State { body: Vec<Stmt> },
    /// Statement expression (ex: appel `print(x)`)
    Expr(Expr),
}

/// `except [TypeExpr] [as name]: body` — ty absent = catch-all.
/// Un ident seul non-classe (`except e:`) = binding catch-all
/// (compat M1 : e reçoit le message/payload).
#[derive(Debug, Clone, PartialEq)]
pub struct ExceptClause {
    pub ty: Option<Expr>,
    pub name: Option<String>,
    pub body: Vec<Stmt>,
}

/// Expression avec position.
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
    /// `f(a, b)` — args peut contenir `Spread(e)` / `Kwarg{name,e}`
    Call { func: Box<Expr>, args: Vec<Expr> },
    /// `*l` dans une liste d'arguments — éclate l'itérable
    Spread(Box<Expr>),
    /// `x = e` dans une liste d'arguments — argument nommé
    Kwarg { name: String, value: Box<Expr> },
    /// `**d` dans une liste d'arguments — éclate un dict en kwargs
    KwSpread(Box<Expr>),
    /// `a + b` etc. (binaire)
    Binary { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr> },
    /// `not x`, `-x`
    Unary { op: UnOp, operand: Box<Expr> },
    /// `[a, b, c]`
    List(Vec<Expr>),
    /// `{k: v, ...}` — littéral dict (clés : int/str/bool)
    DictLit(Vec<(Expr, Expr)>),
    /// `[expr for vars in iter if cond]` — compréhension de liste
    ListComp {
        expr: Box<Expr>,
        vars: Vec<String>,
        iter: Box<Expr>,
        cond: Option<Box<Expr>>,
    },
    /// `{k: v for vars in iter if cond}` — compréhension de dict
    /// `{e, ...}` — littéral set (`{}` reste le dict vide)
    SetLit(Vec<Expr>),
    /// `{e for vars in it if c}` — compréhension set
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
    /// `a if c else b` — expression ternaire
    Ternary {
        cond: Box<Expr>,
        then: Box<Expr>,
        else_: Box<Expr>,
    },
    /// `a < b < c < ...` — comparaisons chaînées (éval unique du milieu)
    CmpChain { first: Box<Expr>, ops: Vec<(BinOp, Expr)> },
    /// `lambda params: expr` — closure capturant son environnement
    Lambda { params: Vec<String>, body: Box<Expr> },
    /// `e.name` — accès à un membre (module : `lib.f`)
    Attr { obj: Box<Expr>, name: String },
    /// `e.name(args)` — appel membre : méthode-desucrée `name(e, args)`
    /// ou, si `e` est un module, appel de membre `name(args)`.
    MethodCall { obj: Box<Expr>, name: String, args: Vec<Expr> },
    /// `l[i]` — indexation (négatifs autorisés)
    Index { obj: Box<Expr>, index: Box<Expr> },
    /// `l[a:b:pas]` — découpe (bornes optionnelles, négatives OK)
    Slice {
        obj: Box<Expr>,
        lo: Option<Box<Expr>>,
        hi: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    /// `f"..."` — parties : Str literal ou expression à interpoler
    FStr(Vec<FPart>),
    /// `expr?` — optionnel : propage none
    Try(Box<Expr>),
}

/// Un morceau de f-string : texte brut ou expression.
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
    Pow,        // **  (associatif à droite)
    FloorDiv,   // //
    In,         // `x in conteneur`
    Is,         // `x is y` — identité
    IsNot,      // `x is not y`
    NotIn,      // `x not in y`
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

/// Le GSP stocke les opérateurs comme u8 ; TryFrom permet le décodage.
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
