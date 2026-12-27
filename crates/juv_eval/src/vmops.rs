//! Small VM-loop arms: unary (Neg/Not/ToBool/Dup) and
//! fusions peephole (CmpJ/CmpJK = binop+saut ; SBin2St/SBinKSt =
//! binop+store) — `Some(saut)` ou `None` = `pc += 1`.

use crate::value::Value;
use crate::vm::{err, Fr, Instr};

pub(super) fn unary(
    ctx: &crate::eval_expr::Ctx,
    env: &crate::env::Env,
    op: &Instr,
    fr: &mut Fr,
    line: u32,
) -> Result<(), crate::error::EvalError> {
    match op {
        Instr::Neg => {
            let x = fr.pop();
            if let Some(r) = crate::dunder::call(ctx, env, &x, "neg", Vec::new(), line)? {
                fr.push(r);
                return Ok(());
            }
            let x = match x {
                Value::Int(i) => match i.checked_neg() {
                    Some(v) => Value::Int(v),
                    None => {
                        return Err(err(&juv_rt::terr!(
                            "i64 overflow (neg) — use `big(n)` for big integers",
                            "débordement i64 (neg) — `big(n)` pour les grands entiers"), line))
                    }
                },
                Value::Float(f) => Value::Float(-f),
                o => {
                    return Err(err(
                        juv_rt::terr!("-'x' not possible on {}", "-'x' impossible sur {}", o.type_name()),
                        line,
                    ))
                }
            };
            fr.push(x);
        }
        Instr::Not => {
            let x = fr.pop();
            fr.push(Value::Bool(!x.truthy()));
        }
        Instr::ToBool => {
            let x = fr.pop();
            fr.push(Value::Bool(x.truthy()));
        }
        Instr::Dup => {
            let x = fr.v.last().cloned().unwrap_or(Value::None);
            fr.push(x);
        }
        _ => return Err(err(&juv_rt::terr!("unknown unary instruction", "instruction unaire inconnue"), line)),
    }
    Ok(())
}

/// Fusions peephole — retourne `Some(saut)` ou `None` = `pc += 1`.
pub(super) fn fused(
    ctx: &crate::eval_expr::Ctx,
    env: &crate::env::Env,
    op: &Instr,
    fr: &mut Fr,
    line: u32,
) -> Result<Option<usize>, crate::error::EvalError> {
    // Object en opérande → dunder (`sbin`) ; sinon slots typés.
    let obj2 = |a: u16, b: u16| {
        matches!(fr.get(a), Value::Object(_)) || matches!(fr.get(b), Value::Object(_))
    };
    match op {
        Instr::CmpJ(a, b, o, t) => {
            let r = if obj2(*a, *b) {
                crate::dunder2::sbin(ctx, env, *o, fr.get(*a), fr.get(*b))
            } else {
                crate::nump::slot_bin(*o, fr, *a, *b, line)
            }?;
            if !r.truthy() {
                return Ok(Some(*t as usize));
            }
        }
        Instr::CmpJK(a, k, o, t) => {
            let l = fr.get(*a);
            let r = if matches!(l, Value::Object(_)) {
                crate::dunder2::sbin(ctx, env, *o, l, Value::Int(*k))
            } else {
                crate::nump::slot_bin_i(*o, fr, *a, *k, line)
            }?;
            if !r.truthy() {
                return Ok(Some(*t as usize));
            }
        }
        Instr::SBin2St(a, b, o, d) => {
            let r = if obj2(*a, *b) {
                crate::dunder2::sbin(ctx, env, *o, fr.get(*a), fr.get(*b))
            } else {
                crate::nump::slot_bin(*o, fr, *a, *b, line)
            }?;
            fr.set(*d, r);
        }
        Instr::SBinKSt(a, k, o, d) => {
            let l = fr.get(*a);
            let r = if matches!(l, Value::Object(_)) {
                crate::dunder2::sbin(ctx, env, *o, l, Value::Int(*k))
            } else {
                crate::nump::slot_bin_i(*o, fr, *a, *k, line)
            }?;
            fr.set(*d, r);
        }
        _ => return Err(err(&juv_rt::terr!("unknown fused instruction", "instruction fusionnée inconnue"), line)),
    }
    Ok(None)
}
