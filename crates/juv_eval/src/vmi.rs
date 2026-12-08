//! Bras itérateurs de la boucle VM : `Iter` (liste/str
//! matérialisée), `IterRange` (`for x in range(...)` PARESSEUX —
//! la liste n'est jamais construite), `Next`, `PopIter`.
//! `IterSt::R` = curseur int (cur, stop, step) — mémoire O(1).

use crate::value::Value;

/// Itérateur d'un `for` de la frame : `V` = items matérialisés +
/// curseur ; `R` = `range` PARESSEUX (cur, stop, step) — le `for x
/// in range(n)` ne matérialise jamais la liste (mémoire O(1)).
pub enum IterSt {
    V(Vec<Value>, usize),
    R(i64, i64, i64),
}

/// Vue d'une frame : `v` = pile partagée, `[base, top)` = locals,
/// `[top, len)` = opérandes. `pop` ne descend jamais sous `top`.
/// `iters` = itérateurs des `for` de la frame — owned : suspendus
/// dans le record `Fsv` pendant les appels aplaties (flatten call).
/// `regs` = registres typés PARALLÈLES à `v` (index absolu) : un
/// slot Int/Float vit dans `regs[base+s]` sans passer par `Value`.
pub struct Fr<'a> {
    pub v: &'a mut Vec<Value>,
    pub regs: &'a mut Vec<crate::vmty::TSlot>,
    pub base: usize,
    pub top: usize,
    pub iters: Vec<IterSt>,
}
impl Fr<'_> {
    #[inline]
    pub fn push(&mut self, x: Value) { self.v.push(x) }
    #[inline]
    pub fn pop(&mut self) -> Value {
        if self.v.len() > self.top { self.v.pop().unwrap() } else { Value::None }
    }
    #[inline]
    pub fn peek(&self) -> Value { self.v.last().cloned().unwrap_or(Value::None) }
    /// Draine les `n` valeurs du haut (ordre conservé).
    #[inline]
    pub fn drain(&mut self, n: usize) -> Vec<Value> {
        self.v.drain(self.v.len() - n..).collect()
    }
    /// Registre du slot `s` (copie — `TSlot` est `Copy`).
    #[inline]
    pub fn ts(&self, s: u16) -> crate::vmty::TSlot {
        self.regs[self.base + s as usize]
    }
    /// Lecture d'un slot — brut typé → `Value` à la frontière.
    #[inline]
    pub fn get(&self, s: u16) -> Value {
        let r = self.ts(s);
        match r.t {
            1 => Value::Int(r.i),
            2 => Value::Float(r.f),
            _ => self.v[self.base + s as usize].clone(),
        }
    }
    /// Écriture d'un slot — Int/Float vivent en brut dans `regs`.
    #[inline]
    pub fn set(&mut self, s: u16, x: Value) {
        let r = &mut self.regs[self.base + s as usize];
        match x {
            Value::Int(i) => { r.i = i; r.t = 1; }
            Value::Float(f) => { r.f = f; r.t = 2; }
            _ => { r.t = 0; self.v[self.base + s as usize] = x; }
        }
    }
    /// Écriture Int directe — zéro `Value` (compteur `range`).
    #[inline]
    pub fn iset(&mut self, s: u16, i: i64) {
        let r = &mut self.regs[self.base + s as usize];
        r.i = i;
        r.t = 1;
    }
}


pub(crate) use crate::vmi2::iter_arm;
