//! RtValue — la valeur runtime Juv, propriété du runtime.
//!
//! Types Send+Sync : prêts pour l'évaluation parallèle et le futur
//! tissu mémoire auto-descriptif (TMAD).
//!
//! `List` est un `Arc<Mutex<Vec>>` : mutation in-place sûre
//! (`xs.push(4)`, `xs[i] = v`) ET partage entre threads verrouillé.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, Mutex};

/// Liste partageable mutable.
pub type JuvList = Arc<Mutex<Vec<RtValue>>>;

/// Dict partageable mutable — BTreeMap → **itération triée et
/// déterministe** (crucial pour la causalité I-5 : l'ordre ne dépend
/// pas du hasard d'une table de hachage).
pub type JuvDict = Arc<Mutex<BTreeMap<RtKey, RtValue>>>;

/// Set partageable mutable — BTreeSet → itération triée déterministe.
pub type JuvSet = Arc<Mutex<BTreeSet<RtKey>>>;

/// Clé de dict : seuls les types hachables simples sont admis.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RtKey {
    Int(i64),
    Str(String),
    Bool(bool),
}

impl RtKey {
    /// Convertit une valeur en clé ; erreur si non hachable.
    pub fn of(v: &RtValue) -> Result<Self, String> {
        match v {
            RtValue::Int(i) => Ok(RtKey::Int(*i)),
            RtValue::Str(s) => Ok(RtKey::Str(s.clone())),
            RtValue::Bool(b) => Ok(RtKey::Bool(*b)),
            other => Err(format!("clé non hachable ({})", other.type_name())),
        }
    }

    /// Reconvertit la clé en valeur (itération `for k in d`).
    pub fn to_value(&self) -> RtValue {
        match self {
            RtKey::Int(i) => RtValue::Int(*i),
            RtKey::Str(s) => RtValue::Str(s.clone()),
            RtKey::Bool(b) => RtValue::Bool(*b),
        }
    }
}

impl fmt::Display for RtKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RtKey::Int(i) => write!(f, "{i}"),
            RtKey::Str(s) => write!(f, "{s}"),
            RtKey::Bool(b) => write!(f, "{}", if *b { "true" } else { "false" }),
        }
    }
}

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
    Dict(JuvDict),
    Set(JuvSet),
    Func(u32),
    Builtin(&'static str),
    /// Lambda (closure) : index dans le registre de juv_eval — le
    /// runtime ne voit que l'identifiant (params, corps et captures
    /// vivent côté évaluateur).
    Closure(u32),
    /// Module importé : index dans le registre de juv_eval (env du
    /// module : defs top-level + top-level exécuté une fois).
    Module(u32),
    /// Classe : index dans l'état runtime (nom + env de méthodes).
    Class(u32),
    /// Instance : index dans l'état runtime (classe + champs).
    Object(u32),
}

impl RtValue {
    /// Construit une liste fraîche.
    pub fn list(items: Vec<RtValue>) -> Self {
        RtValue::List(Arc::new(Mutex::new(items)))
    }

    /// Construit un dict frais.
    pub fn dict(items: BTreeMap<RtKey, RtValue>) -> Self {
        RtValue::Dict(Arc::new(Mutex::new(items)))
    }

    /// Construit un set frais.
    pub fn set(items: std::collections::BTreeSet<RtKey>) -> Self {
        RtValue::Set(Arc::new(Mutex::new(items)))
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
            RtValue::Dict(d) => !d.lock().unwrap().is_empty(),
            RtValue::Set(s) => !s.lock().unwrap().is_empty(),
            RtValue::Func(_) | RtValue::Builtin(_) | RtValue::Closure(_) | RtValue::Module(_)
            | RtValue::Class(_) | RtValue::Object(_) => true,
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
            RtValue::Dict(_) => "dict",
            RtValue::Set(_) => "set",
            RtValue::Func(_) | RtValue::Builtin(_) | RtValue::Closure(_) => "fn",
            RtValue::Module(_) => "module",
            RtValue::Class(_) => "class",
            RtValue::Object(_) => "object",
        }
    }
}

// Les impls PartialEq / Display vivent dans rt_fmt.rs (fichiers ≤150 lignes).
