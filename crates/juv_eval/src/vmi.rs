//! Bras itérateurs de la boucle VM : `Iter` (liste/str
//! matérialisée), `IterRange` (`for x in range(...)` PARESSEUX —
//! la liste n'est jamais construite), `Next`, `PopIter`.
//! `IterSt::R` = curseur int (cur, stop, step) — mémoire O(1).

use crate::error::EvalError;
use crate::value::Value;
use crate::vm::{err, Instr};

/// Itérateur d'un `for` de la frame : `V` = items matérialisés +
/// curseur ; `R` = `range` PARESSEUX (cur, stop, step) — le `for x
/// in range(n)` ne matérialise jamais la liste (mémoire O(1)).
pub enum IterSt {
    V(Vec<Value>, usize),
    R(i64, i64, i64),
}

/// Vue d'une frame : `v` = pile partagée, `[base, top)` = locals,
/// `[top, len)` = opérandes. `pop` ne descend jamais sous `top`.
/// `iters` = itérateurs des `for` de la frame.
pub struct Fr<'a> {
    pub v: &'a mut Vec<Value>,
    pub base: usize,
    pub top: usize,
    pub iters: &'a mut Vec<IterSt>,
}
impl Fr<'_> {
    #[inline]
    pub fn push(&mut self, x: Value) { self.v.push(x) }
    #[inline]
    pub fn pop(&mut self) -> Value {
        if self.v.len() > self.top { self.v.pop().unwrap() } else { Value::None }
    }
    /// Draine les `n` valeurs du haut (ordre conservé).
    #[inline]
    pub fn drain(&mut self, n: usize) -> Vec<Value> {
        self.v.drain(self.v.len() - n..).collect()
    }
    #[inline]
    pub fn get(&self, s: u16) -> Value { self.v[self.base + s as usize].clone() }
    #[inline]
    pub fn set(&mut self, s: u16, x: Value) { self.v[self.base + s as usize] = x; }
}

/// Retourne `Some(saut)` ou `None` = `pc += 1`.
pub(super) fn iter_arm(op: &Instr, fr: &mut Fr, line: u32) -> Result<Option<usize>, EvalError> {
    match op {
        Instr::Iter => {
            let items = match fr.pop() {
                Value::List(l) => l.lock().unwrap().clone(),
                Value::Str(s) => s.chars().map(|c| Value::Str(c.to_string())).collect(),
                o => return Err(err(format!("{} n'est pas itérable", o.type_name()), line)),
            };
            fr.iters.push(IterSt::V(items, 0));
        }
        Instr::IterRange(k) => {
            let pi = |fr: &mut Fr| match fr.pop() {
                Value::Int(i) => Ok(i),
                o => Err(err(format!("range : {} n'est pas int", o.type_name()), line)),
            };
            let (lo, hi, st) = match *k {
                1 => (0, pi(fr)?, 1),
                2 => {
                    let hi = pi(fr)?;
                    (pi(fr)?, hi, 1)
                }
                _ => {
                    let st = pi(fr)?;
                    let hi = pi(fr)?;
                    (pi(fr)?, hi, st)
                }
            };
            if st == 0 {
                return Err(err("range() : pas nul interdit", line));
            }
            fr.iters.push(IterSt::R(lo, hi, st));
        }
        Instr::Next(s, end) => {
            enum Nx {
                Done,
                V(Value),
            }
            let nx = match fr.iters.last_mut() {
                Some(IterSt::V(items, ix)) => {
                    if *ix >= items.len() {
                        Nx::Done
                    } else {
                        let x = items[*ix].clone();
                        *ix += 1;
                        Nx::V(x)
                    }
                }
                Some(IterSt::R(cur, stop, step)) => {
                    let go =
                        if *step > 0 { *cur < *stop } else { *cur > *stop };
                    if !go {
                        Nx::Done
                    } else {
                        let x = Value::Int(*cur);
                        match cur.checked_add(*step) {
                            Some(c) => *cur = c,
                            None => return Ok(Some(*end as usize)),
                        }
                        Nx::V(x)
                    }
                }
                None => return Err(err("itérateur manquant", line)),
            };
            if matches!(nx, Nx::Done) {
                fr.iters.pop();
                return Ok(Some(*end as usize));
            }
            let Nx::V(x) = nx else { unreachable!() };
            fr.set(*s, x);
        }
        Instr::PopIter => {
            fr.iters.pop();
        }
        _ => return Err(err("instruction iter inconnue", line)),
    }
    Ok(None)
}
