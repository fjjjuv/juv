//! Application des opérateurs binaires sur les valeurs.
//!
//! Promotion numérique : int op float → float. `+` concatène aussi
//! les chaînes et les listes (ergonomie Python).

use crate::error::EvalError;
use crate::value::Value;
use juv_rt::RtValue::*;
use juv_syntax::BinOp;

/// Applique un opérateur binaire à deux valeurs.
pub fn apply_binop(op: BinOp, l: Value, r: Value, line: u32) -> Result<Value, EvalError> {
    match (op, l, r) {
        // Promotion numérique
        (op, Int(a), Int(b)) => int_op(op, a, b, line),
        (op, Float(a), Float(b)) => float_op(op, a, b, line),
        (op, Int(a), Float(b)) => float_op(op, a as f64, b, line),
        (op, Float(a), Int(b)) => float_op(op, a, b as f64, line),
        // Concaténation
        (BinOp::Add, Str(a), Str(b)) => Ok(Str(a + &b)),
        (BinOp::Add, List(a), List(b)) => {
            let mut out = a.lock().unwrap().clone();
            out.extend(b.lock().unwrap().iter().cloned());
            Ok(Value::list(out))
        }
        // Égalité structurelle (tous types)
        (BinOp::Eq, a, b) => Ok(Bool(a == b)),
        (BinOp::Ne, a, b) => Ok(Bool(a != b)),
        // Comparaisons chaînes
        (BinOp::Lt, Str(a), Str(b)) => Ok(Bool(a < b)),
        (BinOp::Le, Str(a), Str(b)) => Ok(Bool(a <= b)),
        (BinOp::Gt, Str(a), Str(b)) => Ok(Bool(a > b)),
        (BinOp::Ge, Str(a), Str(b)) => Ok(Bool(a >= b)),
        (op, a, b) => Err(EvalError::new(
            format!(
                "opérateur {op:?} invalide entre {ta} et {tb}",
                ta = a.type_name(),
                tb = b.type_name()
            ),
            line,
        )),
    }
}

fn int_op(op: BinOp, a: i64, b: i64, line: u32) -> Result<Value, EvalError> {
    use juv_rt::RtValue::*;
    Ok(match op {
        BinOp::Add => Int(a.wrapping_add(b)),
        BinOp::Sub => Int(a.wrapping_sub(b)),
        BinOp::Mul => Int(a.wrapping_mul(b)),
        BinOp::Div => {
            if b == 0 {
                return Err(EvalError::new("division par zéro", line));
            }
            Float(a as f64 / b as f64)
        }
        BinOp::Mod => {
            if b == 0 {
                return Err(EvalError::new("modulo par zéro", line));
            }
            Int(a % b)
        }
        BinOp::Eq => Bool(a == b),
        BinOp::Ne => Bool(a != b),
        BinOp::Lt => Bool(a < b),
        BinOp::Gt => Bool(a > b),
        BinOp::Le => Bool(a <= b),
        BinOp::Ge => Bool(a >= b),
        BinOp::And | BinOp::Or => unreachable!("court-circuit géré en amont"),
    })
}

fn float_op(op: BinOp, a: f64, b: f64, line: u32) -> Result<Value, EvalError> {
    use juv_rt::RtValue::*;
    Ok(match op {
        BinOp::Add => Float(a + b),
        BinOp::Sub => Float(a - b),
        BinOp::Mul => Float(a * b),
        BinOp::Div => {
            if b == 0.0 {
                return Err(EvalError::new("division par zéro", line));
            }
            Float(a / b)
        }
        BinOp::Mod => Float(a % b),
        BinOp::Eq => Bool(a == b),
        BinOp::Ne => Bool(a != b),
        BinOp::Lt => Bool(a < b),
        BinOp::Gt => Bool(a > b),
        BinOp::Le => Bool(a <= b),
        BinOp::Ge => Bool(a >= b),
        BinOp::And | BinOp::Or => unreachable!(),
    })
}
