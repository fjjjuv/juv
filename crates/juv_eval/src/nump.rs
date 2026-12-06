//! Fast-paths numériques de la VM (registres spécialisés
//! int/float) : les opérandes sont lues PAR RÉFÉRENCE — aucun
//! clone `Value` ni refcount `Arc` quand les deux côtés sont
//! scalaires ; `None` = le chemin général `apply_binop` reprend.

use crate::binop::{apply_binop, float_op, int_op};
use crate::error::EvalError;
use crate::value::Value;
use crate::vm::Fr;
use juv_syntax::BinOp;

/// `l`/`r` tous deux scalaires int/float → `Some(résultat)`.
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

/// Idem avec `r` = constante i64 (SBinK/CmpJK — un `Value`
/// temporaire en moins).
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

/// Binop slot×slot : fast-path numérique sinon `apply_binop`.
#[inline]
pub(crate) fn slot_bin(
    op: BinOp,
    fr: &Fr,
    a: u16,
    b: u16,
    line: u32,
) -> Result<Value, EvalError> {
    let l = &fr.v[fr.base + a as usize];
    let r = &fr.v[fr.base + b as usize];
    match num_binop(op, l, r, line) {
        Some(x) => x,
        None => apply_binop(op, l.clone(), r.clone(), line),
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
    let l = &fr.v[fr.base + a as usize];
    match num_binop_i(op, l, k, line) {
        Some(x) => x,
        None => apply_binop(op, l.clone(), Value::Int(k), line),
    }
}

/// `Bin` : 2 scalaires au sommet lus par référence → remplacement
/// in place ; sinon pops + `apply_binop` général.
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
