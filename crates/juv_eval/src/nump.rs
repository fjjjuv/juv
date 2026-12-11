//! VM numeric fast paths (specialized int/float registers):
//! operands are read BY REFERENCE — no `Value` clone nor `Arc`
//! refcount when both sides are scalars; `None` = the general
//! `apply_binop` path takes over.

use crate::binop::{apply_binop, float_op, int_op};
use crate::error::EvalError;
use crate::value::Value;
use crate::vm::Fr;
use juv_syntax::BinOp;

/// `l`/`r` both int/float scalars → `Some(result)`.
#[inline]
pub(crate) fn num_binop(
    op: BinOp,
    l: &Value,
    r: &Value,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    use juv_rt::RtValue::*;
    Some(match (l, r) {
        (Int(a), Int(b)) => int_op(op, *a, *b, line),
        (Float(a), Float(b)) => float_op(op, *a, *b, line),
        (Int(a), Float(b)) => float_op(op, *a as f64, *b, line),
        (Float(a), Int(b)) => float_op(op, *a, *b as f64, line),
        _ => return Option::None,
    })
}

/// Same with `r` = i64 constant (SBinK/CmpJK — one fewer
/// temporary `Value`).
#[inline]
pub(crate) fn num_binop_i(
    op: BinOp,
    l: &Value,
    k: i64,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    use juv_rt::RtValue::*;
    Some(match l {
        Int(a) => int_op(op, *a, k, line),
        Float(a) => float_op(op, *a, k as f64, line),
        _ => return Option::None,
    })
}

/// Binop slot×slot : registres typés d'abord (`i64`/`f64` bruts,
/// zero `Value` nor clone), else `Value`/`apply_binop` fast path.
#[inline]
pub(crate) fn slot_bin(
    op: BinOp,
    fr: &Fr,
    a: u16,
    b: u16,
    line: u32,
) -> Result<Value, EvalError> {
    let (ra, rb) = (fr.ts(a), fr.ts(b));
    if ra.t != 0 && rb.t != 0 {
        let la = if ra.t == 1 { ra.i as f64 } else { ra.f };
        let lb = if rb.t == 1 { rb.i as f64 } else { rb.f };
        if ra.t == 1 && rb.t == 1 {
            return int_op(op, ra.i, rb.i, line);
        }
        return float_op(op, la, lb, line);
    }
    let l = fr.get(a);
    let r = fr.get(b);
    match num_binop(op, &l, &r, line) {
        Some(x) => x,
        None => apply_binop(op, l, r, line),
    }
}

/// Binop slot×constante i64 (SBinK/CmpJK).
#[inline]
pub(crate) fn slot_bin_i(
    op: BinOp,
    fr: &Fr,
    a: u16,
    k: i64,
    line: u32,
) -> Result<Value, EvalError> {
    let ra = fr.ts(a);
    match ra.t {
        1 => return int_op(op, ra.i, k, line),
        2 => return float_op(op, ra.f, k as f64, line),
        _ => {}
    }
    let l = fr.get(a);
    match num_binop_i(op, &l, k, line) {
        Some(x) => x,
        None => apply_binop(op, l, Value::Int(k), line),
    }
}

/// `Bin`: 2 scalars on top read by reference → in-place
/// replacement; else pops + general `apply_binop`.
#[inline]
pub(crate) fn stk_bin(
    op: BinOp,
    fr: &mut Fr,
    line: u32,
) -> Result<(), EvalError> {
    let n = fr.v.len();
    if n >= fr.top + 2 {
        if let Some(r) = num_binop(op, &fr.v[n - 2], &fr.v[n - 1], line) {
            fr.v.truncate(n - 2);
            fr.push(r?);
            return Ok(());
        }
    }
    let (r, l) = (fr.pop(), fr.pop());
    fr.push(apply_binop(op, l, r, line)?);
    Ok(())
}
