//! Impls `PartialEq` et `Display` de `RtValue` (séparées : fichiers
//! ≤150 lignes — règle d'architecture Juv).

use crate::RtValue;
use std::fmt;

/// Égalité structurelle (listes et dicts comparés par contenu,
/// avec raccourci d'identité par pointeur).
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
            (Closure(a), Closure(b)) => a == b,
            (Module(a), Module(b)) => a == b,
            (Class(a), Class(b)) | (Object(a), Object(b)) => a == b,
            (List(a), List(b)) => {
                std::sync::Arc::ptr_eq(a, b)
                    || *a.lock().unwrap() == *b.lock().unwrap()
            }
            (Dict(a), Dict(b)) => {
                std::sync::Arc::ptr_eq(a, b)
                    || *a.lock().unwrap() == *b.lock().unwrap()
            }
            (Set(a), Set(b)) => {
                std::sync::Arc::ptr_eq(a, b)
                    || *a.lock().unwrap() == *b.lock().unwrap()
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
            RtValue::Bool(b) => {
                write!(f, "{}", if *b { "true" } else { "false" })
            }
            RtValue::None => write!(f, "none"),
            RtValue::Func(i) => write!(f, "<fn #{i}>"),
            RtValue::Builtin(n) => write!(f, "<builtin {n}>"),
            RtValue::Closure(i) => write!(f, "<lambda #{i}>"),
            RtValue::Module(i) => write!(f, "<module #{i}>"),
            RtValue::Class(_) => write!(f, "<class>"),
            RtValue::Object(_) => write!(f, "<object>"),
            RtValue::List(items) => {
                let inner: Vec<String> = items
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|v| format!("{v}"))
                    .collect();
                write!(f, "[{}]", inner.join(", "))
            }
            RtValue::Set(s) => {
                let g = s.lock().unwrap();
                if g.is_empty() {
                    return write!(f, "set()");
                }
                let inner: Vec<String> =
                    g.iter().map(|k| format!("{k}")).collect();
                write!(f, "{{{}}}", inner.join(", "))
            }
            RtValue::Dict(m) => {
                let g = m.lock().unwrap();
                if let (Some(RtValue::Str(k)), Some(RtValue::Int(i))) = (
                    g.get(&crate::RtKey::Str("__fobj".to_string())),
                    g.get(&crate::RtKey::Str("__foid".to_string())),
                ) {
                    return write!(f, "<objet distant {k}#{i}>");
                }
                let inner: Vec<String> =
                    g.iter().map(|(k, v)| format!("{k}: {v}")).collect();
                write!(f, "{{{}}}", inner.join(", "))
            }
        }
    }
}
