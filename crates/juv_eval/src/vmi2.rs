//! `Iter`/`IterRange`/`Next`/`PopIter` iterator arms of the
//! VM loop (`IterSt`/`Fr` declared in `vmi.rs`).

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use crate::vm::{err, Compiled, Fr, Instr, IterSt};

/// Next item of the current iterator (shared `Next`/`NextG`).
enum Nx {
    Done,
    V(Value),
    /// Item `range` : `i64` brut → registre Int (zéro `Value`).
    I(i64),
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
                let x = *cur;
                // Cursor overflow → loop end (like Done).
                *cur = cur.checked_add(*step).unwrap_or(*stop);
                Ok(Nx::I(x))
            }
        }
        None => Err(err(&juv_rt::terr!("missing iterator", "itérateur manquant"), line)),
    }
}

/// Retourne `Some(saut)` ou `None` = `pc += 1`.
pub(crate) fn iter_arm(
    ctx: &crate::eval_expr::Ctx,
    op: &Instr,
    fr: &mut Fr,
    env: &Env,
    c: &Compiled,
    line: u32,
) -> Result<Option<usize>, EvalError> {
    match op {
        Instr::Iter | Instr::IterP => {
            // Same semantics as the interpreter: list/str/
            // dict (clés, ou paires si `IterP`) /set — helper partagé.
            let v = fr.pop();
            let items = crate::dunder::iterate(
                ctx,
                env,
                &v,
                line,
                matches!(op, Instr::IterP),
            )?;
            fr.iters.push(IterSt::V(items, 0));
        }
        Instr::IterRange(k) => {
            let pi = |fr: &mut Fr| match fr.pop() {
                Value::Int(i) => Ok(i),
                o => Err(err(&juv_rt::terr!("range: {} is not int", "range : {} n'est pas int", o.type_name()), line)),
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
                return Err(err(&juv_rt::terr!("range(): zero step not allowed", "range() : pas nul interdit"), line));
            }
            fr.iters.push(IterSt::R(lo, hi, st));
        }
        Instr::Next(s, end) | Instr::NextG(s, end) => {
            match iter_next(fr, line)? {
                // Done: jump to `end` WITHOUT popping — the
                // loop-end `PopIter` does the pop (normal path and
                // `break` converge on it; popping here killed
                // the outer iterator in nested `for`s).
                Nx::Done => {
                    return Ok(Some(*end as usize));
                }
                Nx::V(x) => {
                    if matches!(op, Instr::NextG(_, _)) {
                        env.set(&c.names[*s as usize], x);
                    } else {
                        fr.set(*s, x);
                    }
                }
                Nx::I(x) => {
                    if matches!(op, Instr::NextG(_, _)) {
                        env.set(&c.names[*s as usize], Value::Int(x));
                    } else {
                        fr.iset(*s, x);
                    }
                }
            }
        }
        Instr::PopIter => {
            fr.iters.pop();
        }
        _ => return Err(err(&juv_rt::terr!("unknown iter instruction", "instruction iter inconnue"), line)),
    }
    Ok(None)
}
