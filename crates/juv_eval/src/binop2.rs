//! Float operators, identity (`is`) and membership (`in`) —
//! split from `binop.rs` (150-line cap).

use crate::error::EvalError;
use crate::value::Value;
use juv_rt::RtValue::*;
use juv_syntax::BinOp;

pub(crate) fn float_op(op: BinOp, a: f64, b: f64, line: u32) -> Result<Value, EvalError> {
    use juv_rt::RtValue::*;
    Ok(match op {
        BinOp::Add => Float(a + b),
        BinOp::Sub => Float(a - b),
        BinOp::Mul => Float(a * b),
        BinOp::Div => {
            if b == 0.0 {
                return Err(EvalError::new(juv_rt::terr!("division by zero", "division par zéro"), line));
            }
            Float(a / b)
        }
        BinOp::Mod => {
            if b == 0.0 {
                return Err(EvalError::new(juv_rt::terr!("modulo by zero", "modulo par zéro"), line));
            }
            // Python: le reste prend le signe du diviseur.
            let r = a % b;
            Float(if r != 0.0 && (r < 0.0) != (b < 0.0) { r + b } else { r })
        }
        BinOp::Pow => Float(a.powf(b)),
        BinOp::FloorDiv => {
            if b == 0.0 {
                return Err(EvalError::new(juv_rt::terr!("division by zero", "division par zéro"), line));
            }
            Float((a / b).floor())
        }
        BinOp::Eq => Bool(a == b),
        BinOp::Ne => Bool(a != b),
        BinOp::Lt => Bool(a < b),
        BinOp::Gt => Bool(a > b),
        BinOp::Le => Bool(a <= b),
        BinOp::Ge => Bool(a >= b),
        BinOp::And | BinOp::Or | BinOp::In | BinOp::NotIn | BinOp::Is | BinOp::IsNot => {
            unreachable!()
        }
    })
}

/// `x is y`: ptr_eq for shared containers, value otherwise.
pub(crate) fn identical(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (List(x), List(y)) => std::sync::Arc::ptr_eq(x, y),
        (Dict(x), Dict(y)) => std::sync::Arc::ptr_eq(x, y),
        _ => a == b,
    }
}

/// `x in c`: substring for Str, structural equality for List.
pub(crate) fn contains(x: &Value, c: &Value, line: u32) -> Result<Value, EvalError> {
    match c {
        Str(s) => match x {
            Str(sub) => Ok(Bool(s.contains(sub.as_str()))),
            other => Err(EvalError::new(
                juv_rt::terr!("'in str' requires a str, not {}", "'in str' exige une str, pas {}", other.type_name()),
                line,
            )),
        },
        List(l) => Ok(Bool(l.lock().unwrap().iter().any(|v| v == x))),
        Dict(d) => {
            let k = juv_rt::RtKey::of(x)
                .map_err(|e| EvalError::new(e, line))?;
            Ok(Bool(d.lock().unwrap().contains_key(&k)))
        }
        Set(s) => {
            let k = juv_rt::RtKey::of(x)
                .map_err(|e| EvalError::new(e, line))?;
            Ok(Bool(s.lock().unwrap().contains(&k)))
        }
        other => Err(EvalError::new(
            juv_rt::terr!("'in' on non-container ({})", "'in' sur non-conteneur ({})", other.type_name()),
            line,
        )),
    }
}
