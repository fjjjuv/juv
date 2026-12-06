//! Erreurs et flux de contrôle de l'évaluateur.

/// Erreur d'exécution avec ligne source.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalError {
    pub msg: String,
    pub line: u32,
    /// Sentinelle interne : propagation `expr?` (retour `none`
    /// anticipé) — n'est PAS une erreur attrapable par `except`.
    pub propagate: bool,
    /// Valeur levée par `raise v` (objet de classe = exception
    /// typée, string = message). `None` pour les erreurs internes.
    pub payload: Option<crate::value::Value>,
}

impl EvalError {
    pub fn new(msg: impl Into<String>, line: u32) -> Self {
        Self {
            msg: msg.into(),
            line,
            propagate: false,
            payload: None,
        }
    }

    /// `raise v` — la valeur devient le payload (filtrable par
    /// `except MaClasse:`).
    pub fn raised(v: crate::value::Value, line: u32) -> Self {
        Self {
            msg: format!("{v}"),
            line,
            propagate: false,
            payload: Some(v),
        }
    }

    /// Sentinelle de propagation `none` (`x?` avec x = none).
    pub fn propagate_none(line: u32) -> Self {
        Self {
            msg: "propagation none".into(),
            line,
            propagate: true,
            payload: None,
        }
    }
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ligne {}: {}", self.line, self.msg)
    }
}

impl std::error::Error for EvalError {}

/// Cible d'un appel terminal (C6 suite — TCO mutuelle) : la fn à
/// reboucler dans le trampoline — `home`/`skey` comme `call_func`.
pub(crate) struct TC {
    pub i: u32,
    pub home: Option<crate::env::Env>,
    pub skey: u64,
    pub args: Vec<crate::value::Value>,
}

impl std::fmt::Debug for TC {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "TC{{i:{}, skey:{}, args:{}}}",
            self.i,
            self.skey,
            self.args.len()
        )
    }
}

/// Flux de contrôle d'un bloc : valeur normale ou propagation.
/// `Normal(v)` — tout bloc produit la valeur de sa dernière
/// expression (retour implicite, Juv est expression-orienté).
#[derive(Debug)]
pub(crate) enum Flow {
    Normal(crate::value::Value),
    Return(crate::value::Value),
    /// `return f(args)` où f est une fn nommée (C6 TCO — mutuelle
    /// comprise) : propagé comme Return jusqu'à `call_func`, qui
    /// reboucle sans empiler (pile constante même pour f↔g).
    TailCall(Box<TC>),
    Break,
    Continue,
}


