//! Tables `Rt` hors `rt.rs` (≤150) : `fn → classe définissante`
//! (curseur `super()`) + fns marquées `@staticmethod`.

use crate::closures::ClosureBody;
use crate::rt::Rt;
use crate::value::Value;

impl Rt {
    /// `fn_index → class_idx` — posé quand `class X` est exécutée
    /// (chape méthode, y.c. via décorateurs : l'index survit).
    pub fn set_fn_class(&self, f: u32, c: u32) {
        self.fn_class.lock().unwrap().insert(f, c);
    }

    /// La classe définissant la fn `f`, si c'est une méthode.
    pub fn fn_class_of(&self, f: u32) -> Option<u32> {
        self.fn_class.lock().unwrap().get(&f).copied()
    }

    /// `fn_index` sous-jacent d'une valeur appelable.
    pub fn fn_index_of_val(&self, v: &Value) -> Option<u32> {
        match v {
            Value::Func(i) => Some(*i),
            Value::Closure(i) => match self.closure_body(*i)?.0 {
                ClosureBody::BoundFn(j) => Some(j),
                _ => None,
            },
            _ => None,
        }
    }

    /// `@staticmethod` — `obj.m(args)` n'injecte PAS `self`.
    pub fn mark_static(&self, f: u32) {
        self.static_fns.lock().unwrap().insert(f);
    }

    /// Le fn index `f` est-il marqué `@staticmethod` ?
    pub fn is_static(&self, f: u32) -> bool {
        self.static_fns.lock().unwrap().contains(&f)
    }
}
