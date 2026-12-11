//! RtValue — the Juv runtime value, owned by the runtime.
//!
//! Send+Sync types: ready for parallel evaluation and the future
//! tissu mémoire auto-descriptif (TMAD).
//!
//! `List` is an `Arc<Mutex<Vec>>`: safe in-place mutation
//! (`xs.push(4)`, `xs[i] = v`) AND locked sharing between threads.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, Mutex};

/// Liste partageable mutable.
pub type JuvList = Arc<Mutex<Vec<RtValue>>>;

/// Dict partageable mutable — BTreeMap → **itération triée et
/// **deterministic** (crucial for I-5 causality: order doesn't
/// depend on a hash table's chance).
pub type JuvDict = Arc<Mutex<BTreeMap<RtKey, RtValue>>>;

/// Set partageable mutable — BTreeSet → itération triée déterministe.
pub type JuvSet = Arc<Mutex<BTreeSet<RtKey>>>;

/// Dict key: only simple hashable types are admitted.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RtKey {
    Int(i64),
    Str(String),
    Bool(bool),
}

impl RtKey {
    /// Converts a value to a key; error if unhashable.
    pub fn of(v: &RtValue) -> Result<Self, String> {
        match v {
            RtValue::Int(i) => Ok(RtKey::Int(*i)),
            RtValue::Str(s) => Ok(RtKey::Str(s.clone())),
            RtValue::Bool(b) => Ok(RtKey::Bool(*b)),
            other => Err(crate::terr!("unhashable key ({})", "clé non hachable ({})", other.type_name())),
        }
    }

    /// Converts the key back to a value (`for k in d` iteration).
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

/// Juv value at runtime. `Func` indexes the user-function
/// table; `Builtin` names a native function.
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
    /// Lambda (closure): index into juv_eval's registry — the
    /// runtime only sees the identifier (params, body and captures
    /// live on the evaluator side).
    Closure(u32),
    /// Imported module: index into juv_eval's registry (module env:
    /// top-level defs + top-level executed once).
    Module(u32),
    /// Class: index into runtime state (name + method env).
    Class(u32),
    /// Instance: index into runtime state (class + fields).
    Object(u32),
}

impl RtValue {
    /// Builds a fresh list.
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

    /// Python-style truthiness: 0, "", none, [] are false.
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

    /// Type name for error messages.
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

// The PartialEq / Display impls live in rt_fmt.rs (≤150-line files).
