//! Tenseurs n-dim (M8 v0) — listes imbriquées Int/Float Juv ;
//! `n_add`/`n_mul` élément par élément (+ broadcast scalaire),
//! `n_dot` = produit scalaire / matmul 2-D, `n_shape`/`n_get`/`n_set`
//! introspection, `n_tensor(dims[,fill])` constructeur.
//! Helpers de parcours dans `tensaux.rs`.

use crate::rt_value::RtValue;
use crate::tensaux as tx;

pub const T_FNS: &[&str] = &[
    "n_tensor", "n_shape", "n_get", "n_set", "n_add", "n_mul", "n_dot",
];

pub fn call_t(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "n_tensor" => {
            let Some(RtValue::List(_)) = args.first() else {
                return Err("n_tensor(dims[, fill]) attendu".into());
            };
            let fill = args.get(1).cloned().unwrap_or(RtValue::Int(0));
            Ok(tx::build(&tx::dims_of(args.first().unwrap())?, fill))
        }
        "n_shape" => {
            let Some(t) = args.first() else {
                return Err("n_shape(t) attendu".into());
            };
            Ok(tx::list_of(
                tx::shape(t).iter().map(|d| RtValue::Int(*d as i64)).collect(),
            ))
        }
        "n_get" => {
            let (Some(t), Some(RtValue::List(ix))) = (args.first(), args.get(1))
            else {
                return Err("n_get(t, [i, j…]) attendu".into());
            };
            tx::get_in(t, ix)
        }
        "n_set" => {
            let (Some(t), Some(RtValue::List(ix)), Some(v)) =
                (args.first(), args.get(1), args.get(2))
            else {
                return Err("n_set(t, [i, j…], v) attendu".into());
            };
            tx::set_in(t, ix, v.clone())
        }
        "n_add" | "n_mul" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err(format!("{name}(t, t|scalaire) attendu"));
            };
            ew(a, b, name == "n_mul")
        }
        "n_dot" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err("n_dot(t, t) attendu".into());
            };
            dot(a, b)
        }
        _ => Err(format!("builtin inconnu '{name}'")),
    }
}

/// Élément par élément ; l'un des côtés peut être un scalaire.
fn ew(a: &RtValue, b: &RtValue, mul: bool) -> Result<RtValue, String> {
    match (a, b) {
        (RtValue::List(la), RtValue::List(lb)) => {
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

/// flat·flat → somme des produits ; 2-D×2-D → matmul (colonnes de b).
fn dot(a: &RtValue, b: &RtValue) -> Result<RtValue, String> {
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
