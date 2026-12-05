//! Erreurs et flux de contrôle de l'évaluateur.

/// Erreur d'exécution avec ligne source.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalError {
    pub msg: String,
    pub line: u32,
}

impl EvalError {
    pub fn new(msg: impl Into<String>, line: u32) -> Self {
        Self { msg: msg.into(), line }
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


