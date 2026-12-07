//! Bras itérateurs de la boucle VM : `Iter` (liste/str
//! matérialisée), `IterRange` (`for x in range(...)` PARESSEUX —
//! la liste n'est jamais construite), `Next`, `PopIter`.
//! `IterSt::R` = curseur int (cur, stop, step) — mémoire O(1).

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use crate::vm::{err, Compiled, Instr};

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
pub struct Fr<'a> {
    pub v: &'a mut Vec<Value>,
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
    #[inline]
    pub fn get(&self, s: u16) -> Value { self.v[self.base + s as usize].clone() }
    #[inline]
    pub fn set(&mut self, s: u16, x: Value) { self.v[self.base + s as usize] = x; }
}

/// Item suivant de l'itérateur courant (partagé `Next`/`NextG`).
enum Nx {
    Done,
    V(Value),
}
fn iter_next(fr: &mut Fr, line: u32) -> Result<Nx, EvalError> {
    match fr.iters.last_mut() {
        Some(IterSt::V(items, ix)) => {
            if *ix >= items.len() {
                Ok(Nx::Done)
            } else {
                let x = items[*ix].clone();
                *ix += 1;
                Ok(Nx::V(x))
            }
        }
        Some(IterSt::R(cur, stop, step)) => {
            let go = if *step > 0 { *cur < *stop } else { *cur > *stop };
            if !go {
                Ok(Nx::Done)
            } else {
                let x = Value::Int(*cur);
                // Débordement du curseur → fin de boucle (comme Done).
                *cur = cur.checked_add(*step).unwrap_or(*stop);
                Ok(Nx::V(x))
            }
        }
        None => Err(err("itérateur manquant", line)),
    }
}

/// Retourne `Some(saut)` ou `None` = `pc += 1`.
pub(super) fn iter_arm(
    op: &Instr,
    fr: &mut Fr,
    env: &Env,
    c: &Compiled,
    line: u32,
) -> Result<Option<usize>, EvalError> {
    match op {
        Instr::Iter | Instr::IterP => {
            // Mêmes sémantiques que l'interpréteur : liste/str/
            // dict (clés, ou paires si `IterP`) /set — helper partagé.
            let v = fr.pop();
            let items = crate::eval_stmt::iter_items(
                &v,
                line,
                matches!(op, Instr::IterP),
            )?;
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
        Instr::Next(s, end) | Instr::NextG(s, end) => {
            match iter_next(fr, line)? {
                Nx::Done => {
                    fr.iters.pop();
                    return Ok(Some(*end as usize));
                }
                Nx::V(x) => {
                    if matches!(op, Instr::NextG(_, _)) {
                        env.set(&c.names[*s as usize], x);
                    } else {
                        fr.set(*s, x);
                    }
                }
            }
        }
        Instr::PopIter => {
            fr.iters.pop();
        }
        _ => return Err(err("instruction iter inconnue", line)),
    }
    Ok(None)
}
