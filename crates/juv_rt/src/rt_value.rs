//! RtValue — la valeur runtime Juv, propriété du runtime.
//!
//! Types Send+Sync : prêts pour l'évaluation parallèle et le futur
//! tissu mémoire auto-descriptif (TMAD).
//!
//! `List` est un `Arc<Mutex<Vec>>` : mutation in-place sûre
//! (`xs.push(4)`, `xs[i] = v`) ET partage entre threads verrouillé.

use std::fmt;
use std::sync::{Arc, Mutex};

/// Liste partageable mutable.
pub type JuvList = Arc<Mutex<Vec<RtValue>>>;

/// Valeur Juv à l'exécution. `Func` indexe la table des fonctions
/// utilisateur ; `Builtin` nomme une fonction native.
#[derive(Debug, Clone)]
pub enum RtValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    None,
    List(JuvList),
    Func(u32),
    Builtin(&'static str),
}

impl RtValue {
    /// Construit une liste fraîche.
    pub fn list(items: Vec<RtValue>) -> Self {
        RtValue::List(Arc::new(Mutex::new(items)))
    }

    /// Vérité façon Python : 0, "", none, [] sont faux.
    pub fn truthy(&self) -> bool {
        match self {
            RtValue::Bool(b) => *b,
            RtValue::Int(v) => *v != 0,
            RtValue::Float(v) => *v != 0.0,
            RtValue::Str(s) => !s.is_empty(),
            RtValue::None => false,
            RtValue::List(l) => !l.lock().unwrap().is_empty(),
            RtValue::Func(_) | RtValue::Builtin(_) => true,
        }
    }

    /// Nom de type pour les messages d'erreur.
    pub fn type_name(&self) -> &'static str {
        match self {
            RtValue::Int(_) => "int",
            RtValue::Float(_) => "float",
            RtValue::Str(_) => "str",
            RtValue::Bool(_) => "bool",
            RtValue::None => "none",
            RtValue::List(_) => "list",
            RtValue::Func(_) | RtValue::Builtin(_) => "fn",
        }
    }
}

/// Égalité structurelle (les listes se comparent par contenu).
impl PartialEq for RtValue {
    fn eq(&self, other: &Self) -> bool {
        use RtValue::*;
        match (self, other) {
            (Int(a), Int(b)) => a == b,
            (Float(a), Float(b)) => a == b,
            (Str(a), Str(b)) => a == b,
            (Bool(a), Bool(b)) => a == b,
            (None, None) => true,
            (Func(a), Func(b)) => a == b,
            (Builtin(a), Builtin(b)) => a == b,
            (List(a), List(b)) => {
                std::sync::Arc::ptr_eq(a, b) || *a.lock().unwrap() == *b.lock().unwrap()
            }
            _ => false,
        }
    }
}

impl fmt::Display for RtValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RtValue::Int(v) => write!(f, "{v}"),
            RtValue::Float(v) => {
                if v.fract() == 0.0 && v.is_finite() {
                    write!(f, "{v:.1}")
                } else {
                    write!(f, "{v}")
                }
            }
            RtValue::Str(s) => write!(f, "{s}"),
            RtValue::Bool(b) => write!(f, "{}", if *b { "true" } else { "false" }),
            RtValue::None => write!(f, "none"),
            RtValue::Func(i) => write!(f, "<fn #{i}>"),
            RtValue::Builtin(n) => write!(f, "<builtin {n}>"),
            RtValue::List(items) => {
                let inner: Vec<String> =
                    items.lock().unwrap().iter().map(|v| format!("{v}")).collect();
                write!(f, "[{}]", inner.join(", "))
            }
        }
    }
}
