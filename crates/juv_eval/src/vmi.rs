//! Iterator arms of the VM loop: `Iter` (list/str
//! matérialisée), `IterRange` (`for x in range(...)` PARESSEUX —
//! the list is never built), `Next`, `PopIter`.
//! `IterSt::R` = curseur int (cur, stop, step) — mémoire O(1).

use crate::value::Value;

/// A frame `for` iterator: `V` = materialized items + cursor;
/// `R` = LAZY `range` (cur, stop, step) — `for x
/// in range(n)` never materializes the list (O(1) memory).
pub enum IterSt {
    V(Vec<Value>, usize),
    R(i64, i64, i64),
}

/// A frame's view: `v` = shared stack, `[base, top)` = locals,
/// `[top, len)` = operands. `pop` never goes under `top`.
/// `iters` = the frame's `for` iterators — owned: suspended
/// in the `Fsv` record during flattened calls (flatten call).
/// `regs` = typed registers PARALLEL to `v` (absolute index): an
/// Int/Float slot lives in `regs[base+s]` without a `Value`.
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
    /// Drains the top `n` values (order preserved).
    #[inline]
    pub fn drain(&mut self, n: usize) -> Vec<Value> {
        self.v.drain(self.v.len() - n..).collect()
    }
    /// Register of slot `s` (copy — `TSlot` is `Copy`).
    #[inline]
    pub fn ts(&self, s: u16) -> crate::vmty::TSlot {
        self.regs[self.base + s as usize]
    }
    /// Slot read — raw typed → `Value` at the boundary.
    #[inline]
    pub fn get(&self, s: u16) -> Value {
        let r = self.ts(s);
        match r.t {
            1 => Value::Int(r.i),
            2 => Value::Float(r.f),
            _ => self.v[self.base + s as usize].clone(),
        }
    }
    /// Slot write — Int/Float live raw in `regs`.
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
