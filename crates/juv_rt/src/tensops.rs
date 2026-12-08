//! `ew`/`dot` — opérations CPU des tenseurs (scindé de `tensns.rs`
//! règle 150) : élément par élément (+ broadcast scalaire) et
//! produit scalaire / matmul 2-D.

use crate::rt_value::RtValue;
use crate::tensaux as tx;

/// Élément par élément ; l'un des côtés peut être un scalaire.
pub fn ew(a: &RtValue, b: &RtValue, mul: bool) -> Result<RtValue, String> {
    match (a, b) {
        (RtValue::List(la), RtValue::List(lb)) => {
            if std::sync::Arc::ptr_eq(la, lb) {
                // Même liste des deux côtés : un seul verrou (le
                // Mutex n'est pas réentrant — double lock = deadlock).
                let g = la.lock().unwrap();
                let v: Result<Vec<_>, _> =
                    g.iter().map(|x| ew(x, x, mul)).collect();
                return Ok(tx::list_of(v?));
            }
            let (ga, gb) = (la.lock().unwrap(), lb.lock().unwrap());
            if ga.len() != gb.len() {
                return Err("tenseurs de formes différentes".into());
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
            _ => Err("opérande non numérique".into()),
        },
    }
}

/// `Σ t` — somme de toutes les cases (palier CPU de `n_sum` ;
/// Int renvoyé quand toutes les cases sont entières).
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
            _ => Err("n_sum : case non numérique".into()),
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

/// flat·flat → somme des produits ; 2-D×2-D → matmul (colonnes de b).
pub fn dot(a: &RtValue, b: &RtValue) -> Result<RtValue, String> {
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa.len() == 1 && sb.len() == 1 {
        let (Some(x), Some(y)) = (tx::num_vec(a), tx::num_vec(b)) else {
            return Err("n_dot : vecteurs numériques attendus".into());
        };
        if x.len() != y.len() {
            return Err("n_dot : tailles différentes".into());
        }
        return Ok(RtValue::Float(x.iter().zip(y.iter()).map(|(p, q)| p * q).sum()));
    }
    if sa.len() == 2 && sb.len() == 2 {
        let (RtValue::List(rows), RtValue::List(cols)) = (a, b) else {
            unreachable!()
        };
        if sa[1] != sb[0] {
            return Err("n_dot : dimensions incompatibles".into());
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
                    return Err("n_dot : case non numérique".into());
                };
                row.push(RtValue::Float(s));
            }
            out.push(tx::list_of(row));
        }
        return Ok(tx::list_of(out));
    }
    Err("n_dot : 1-D ou 2-D attendu".into())
}
