//! Erreurs et flux de contrôle de l'évaluateur.

/// Erreur d'exécution avec ligne source.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalError {
    pub msg: String,
    pub line: u32,
    /// Sentinelle interne : propagation `expr?` (retour `none`
    /// anticipé) — n'est PAS une erreur attrapable par `except`.
    pub propagate: bool,
}

impl EvalError {
    pub fn new(msg: impl Into<String>, line: u32) -> Self {
        Self { msg: msg.into(), line, propagate: false }
    }

    /// Sentinelle de propagation `none` (`x?` avec x = none).
    pub fn propagate_none(line: u32) -> Self {
        Self { msg: "propagation none".into(), line, propagate: true }
    }
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ligne {}: {}", self.line, self.msg)
    }
}

impl std::error::Error for EvalError {}

/// Flux de contrôle d'un bloc : valeur normale ou propagation.
/// `Normal(v)` — tout bloc produit la valeur de sa dernière
/// expression (retour implicite, Juv est expression-orienté).
#[derive(Debug)]
pub(crate) enum Flow {
    Normal(crate::value::Value),
    Return(crate::value::Value),
    Break,
    Continue,
}


