//! `dot` — produit scalaire / matmul 2-D, CPU stage of
//! `n_dot` (split from `tensops.rs` rule 150).

use crate::rt_value::RtValue;
use crate::tensaux as tx;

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
