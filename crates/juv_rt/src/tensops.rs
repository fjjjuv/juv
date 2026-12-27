//! `ew`/`dot` — CPU tensor operations (split from `tensns.rs`
//! rule 150): element-wise (+ scalar broadcast) and
//! produit scalaire / matmul 2-D.

use crate::rt_value::RtValue;
use crate::tensaux as tx;

/// Element-wise; either side may be a scalar.
pub fn ew(a: &RtValue, b: &RtValue, mul: bool) -> Result<RtValue, String> {
    match (a, b) {
        (RtValue::List(la), RtValue::List(lb)) => {
            if std::sync::Arc::ptr_eq(la, lb) {
                // Same list on both sides: a single lock (the
                // Mutex isn't reentrant — double lock = deadlock).
                let g = la.lock().unwrap();
                let v: Result<Vec<_>, _> =
                    g.iter().map(|x| ew(x, x, mul)).collect();
                return Ok(tx::list_of(v?));
            }
            let (ga, gb) = (la.lock().unwrap(), lb.lock().unwrap());
            if ga.len() != gb.len() {
                return Err(crate::terr!("tensors with different shapes", "tenseurs de formes différentes"));
            }
            let v: Result<Vec<_>, _> =
                ga.iter().zip(gb.iter()).map(|(x, y)| ew(x, y, mul)).collect();
            Ok(tx::list_of(v?))
        }
        (RtValue::List(la), _) => {
            let g = la.lock().unwrap();
            let v: Result<Vec<_>, _> = g.iter().map(|x| ew(x, b, mul)).collect();
            Ok(tx::list_of(v?))
        }
        (_, RtValue::List(_)) => ew(b, a, mul),
        _ => match (tx::num(a), tx::num(b)) {
            (Some(x), Some(y)) => Ok(RtValue::Float(if mul { x * y } else { x + y })),
            _ => Err(crate::terr!("non-numeric operand", "opérande non numérique")),
        },
    }
}

/// Element-wise avec broadcast scalaire — `op` ∈ `-`, `/`, `^`
/// (B19 : vectorisation R — `n_add`/`n_mul` ont `ew` ci-dessus).
/// Non commutatif : `(List, scalar)` ET `(scalar, List)` gérés
/// sans inversion (contrairement à `ew` qui swappe).
pub fn ew_op(a: &RtValue, b: &RtValue, op: &str) -> Result<RtValue, String> {
    match (a, b) {
        (RtValue::List(la), RtValue::List(lb)) => {
            if std::sync::Arc::ptr_eq(la, lb) {
                let g = la.lock().unwrap();
                let v: Result<Vec<_>, _> =
                    g.iter().map(|x| ew_op(x, x, op)).collect();
                return Ok(tx::list_of(v?));
            }
            let (ga, gb) = (la.lock().unwrap(), lb.lock().unwrap());
            if ga.len() != gb.len() {
                return Err(crate::terr!("tensors with different shapes", "tenseurs de formes différentes"));
            }
            let v: Result<Vec<_>, _> = ga.iter().zip(gb.iter())
                .map(|(x, y)| ew_op(x, y, op)).collect();
            Ok(tx::list_of(v?))
        }
        (RtValue::List(la), _) => {
            let g = la.lock().unwrap();
            let v: Result<Vec<_>, _> =
                g.iter().map(|x| ew_op(x, b, op)).collect();
            Ok(tx::list_of(v?))
        }
        (_, RtValue::List(lb)) => {
            let g = lb.lock().unwrap();
            let v: Result<Vec<_>, _> =
                g.iter().map(|y| ew_op(a, y, op)).collect();
            Ok(tx::list_of(v?))
        }
        _ => match (tx::num(a), tx::num(b)) {
            (Some(x), Some(y)) => Ok(RtValue::Float(match op {
                "-" => x - y,
                "/" => x / y,
                "^" => x.powf(y),
                _ => return Err(format!("ew_op: {op}")),
            })),
            _ => Err(crate::terr!("non-numeric operand", "opérande non numérique")),
        },
    }
}

/// `Σ t` — sum of all cells (CPU stage of `n_sum`;
/// Int returned when all cells are integers).
pub fn sum_t(a: &RtValue) -> Result<RtValue, String> {
    fn go(v: &RtValue, acc: &mut f64, ints: &mut bool) -> Result<(), String> {
        match v {
            RtValue::List(l) => {
                for x in l.lock().unwrap().iter() {
                    go(x, acc, ints)?;
                }
                Ok(())
            }
            RtValue::Int(i) => {
                *acc += *i as f64;
                Ok(())
            }
            RtValue::Float(f) => {
                *ints = false;
                *acc += f;
                Ok(())
            }
            _ => Err(crate::terr!("n_sum: non-numeric cell", "n_sum : case non numérique")),
        }
    }
    let (mut acc, mut ints) = (0.0, true);
    go(a, &mut acc, &mut ints)?;
    Ok(if ints {
        RtValue::Int(acc as i64)
    } else {
        RtValue::Float(acc)
    })
}

/// flat·flat → sum of products; 2-D×2-D → matmul (columns of b).
pub fn dot(a: &RtValue, b: &RtValue) -> Result<RtValue, String> {
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa.len() == 1 && sb.len() == 1 {
        let (Some(x), Some(y)) = (tx::num_vec(a), tx::num_vec(b)) else {
            return Err(crate::terr!("n_dot: numeric vectors expected", "n_dot : vecteurs numériques attendus"));
        };
        if x.len() != y.len() {
            return Err(crate::terr!("n_dot: different sizes", "n_dot : tailles différentes"));
        }
        return Ok(RtValue::Float(x.iter().zip(y.iter()).map(|(p, q)| p * q).sum()));
    }
    if sa.len() == 2 && sb.len() == 2 {
        let (RtValue::List(rows), RtValue::List(cols)) = (a, b) else {
            unreachable!()
        };
        if sa[1] != sb[0] {
            return Err(crate::terr!("n_dot: incompatible dimensions", "n_dot : dimensions incompatibles"));
        }
        let (rs, cs) = (rows.lock().unwrap(), cols.lock().unwrap());
        let mut out = Vec::new();
        for r in rs.iter() {
            let mut row = Vec::new();
            for c in 0..sb[1] {
                let col: Vec<f64> = cs
                    .iter()
                    .filter_map(|rr| match rr {
                        RtValue::List(v) => v.lock().unwrap().get(c).and_then(tx::num),
                        _ => None,
                    })
                    .collect();
                let RtValue::Float(s) =
                    dot(r, &tx::list_of(col.into_iter().map(RtValue::Float).collect()))?
                else {
                    return Err(crate::terr!("n_dot: non-numeric cell", "n_dot : case non numérique"));
                };
                row.push(RtValue::Float(s));
            }
            out.push(tx::list_of(row));
        }
        return Ok(tx::list_of(out));
    }
    Err(crate::terr!("n_dot: 1-D or 2-D expected", "n_dot : 1-D ou 2-D attendu"))
}
