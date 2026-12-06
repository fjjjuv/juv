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
        // Appartenance : `x in conteneur` (avant la promotion numérique)
        (BinOp::In, a, b) => contains(&a, &b, line),
        (BinOp::NotIn, a, b) => Ok(Bool(!contains(&a, &b, line)?.truthy())),
        // Identité : `is` = même objet (ptr) pour les types partagés,
        // égalité de valeur pour les scalaires immuables.
        (BinOp::Is, a, b) => Ok(Bool(identical(&a, &b))),
        (BinOp::IsNot, a, b) => Ok(Bool(!identical(&a, &b))),
        // Promotion numérique
        (op, Int(a), Int(b)) => int_op(op, a, b, line),
        (op, Float(a), Float(b)) => float_op(op, a, b, line),
        (op, Int(a), Float(b)) => float_op(op, a as f64, b, line),
        (op, Float(a), Int(b)) => float_op(op, a, b as f64, line),
        // Concaténation et répétition
        (BinOp::Add, Str(a), Str(b)) => Ok(Str(a + &b)),
        (BinOp::Mul, Str(a), Int(n)) => Ok(Str(a.repeat(n.max(0) as usize))),
        (BinOp::Mul, Int(n), Str(a)) => Ok(Str(a.repeat(n.max(0) as usize))),
        (BinOp::Mul, List(l), Int(n)) => {
            let items = l.lock().unwrap();
            let mut out = Vec::with_capacity(items.len() * n.max(0) as usize);
            for _ in 0..n.max(0) {
                out.extend(items.iter().cloned());
            }
            Ok(Value::list(out))
        }
        (BinOp::Mul, Int(n), List(l)) => {
            let items = l.lock().unwrap();
            let mut out = Vec::with_capacity(items.len() * n.max(0) as usize);
            for _ in 0..n.max(0) {
                out.extend(items.iter().cloned());
            }
            Ok(Value::list(out))
        }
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

pub(crate) fn int_op(op: BinOp, a: i64, b: i64, line: u32) -> Result<Value, EvalError> {
    use juv_rt::RtValue::*;
    // Débordement → erreur propre, jamais de wrap silencieux.
    let ovf = |what: &str| EvalError::new(format!("débordement i64 ({what})"), line);
    Ok(match op {
        BinOp::Add => Int(a.checked_add(b).ok_or_else(|| ovf("add"))?),
        BinOp::Sub => Int(a.checked_sub(b).ok_or_else(|| ovf("sub"))?),
        BinOp::Mul => Int(a.checked_mul(b).ok_or_else(|| ovf("mul"))?),
        BinOp::Div => {
            if b == 0 {
                return Err(EvalError::new("division par zéro", line));
            }
            match a.checked_div(b) {
                Some(_) => Float(a as f64 / b as f64),
                _ => return Err(ovf("div")),
            }
        }
        BinOp::Mod => {
            if b == 0 {
                return Err(EvalError::new("modulo par zéro", line));
            }
            Int(a.checked_rem(b).ok_or_else(|| ovf("mod"))?)
        }
        BinOp::Pow => {
            if b >= 0 {
                Int(a.checked_pow(b as u32).ok_or_else(|| ovf("pow"))?)
            } else {
                Float((a as f64).powf(b as f64))
            }
        }
        BinOp::FloorDiv => {
            if b == 0 {
                return Err(EvalError::new("division par zéro", line));
            }
            // Division plancher (sémantique Python) : -7//2 = -4.
            let q = a.checked_div(b).ok_or_else(|| ovf("//"))?;
            let r = a.checked_rem(b).ok_or_else(|| ovf("//"))?;
            Int(if r != 0 && (r < 0) != (b < 0) { q - 1 } else { q })
        }
        BinOp::Eq => Bool(a == b),
        BinOp::Ne => Bool(a != b),
        BinOp::Lt => Bool(a < b),
        BinOp::Gt => Bool(a > b),
        BinOp::Le => Bool(a <= b),
        BinOp::Ge => Bool(a >= b),
        BinOp::And | BinOp::Or | BinOp::In | BinOp::NotIn | BinOp::Is | BinOp::IsNot => {
            unreachable!("court-circuit / contenance / identité gérés en amont")
        }
    })
}

pub(crate) fn float_op(op: BinOp, a: f64, b: f64, line: u32) -> Result<Value, EvalError> {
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
        BinOp::Pow => Float(a.powf(b)),
        BinOp::FloorDiv => {
            if b == 0.0 {
                return Err(EvalError::new("division par zéro", line));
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

/// `x is y` : ptr_eq pour les conteneurs partagés, valeur sinon.
fn identical(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (List(x), List(y)) => std::sync::Arc::ptr_eq(x, y),
        (Dict(x), Dict(y)) => std::sync::Arc::ptr_eq(x, y),
        _ => a == b,
    }
}

/// `x in c` : sous-chaîne pour Str, égalité structurelle pour List.
fn contains(x: &Value, c: &Value, line: u32) -> Result<Value, EvalError> {
    match c {
        Str(s) => match x {
            Str(sub) => Ok(Bool(s.contains(sub.as_str()))),
            other => Err(EvalError::new(
                format!("'in str' exige une str, pas {}", other.type_name()),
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
            format!("'in' sur non-conteneur ({})", other.type_name()),
            line,
        )),
    }
}
