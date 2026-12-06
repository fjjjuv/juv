//! Helpers tenseurs (M8) : `build`/`shape`/`get_in`/`set_in`/`dims_of`
//! `list_of`/`num`/`num_vec` — listes imbriquées Int/Float Juv.

use crate::rt_value::RtValue;
use std::sync::{Arc, Mutex};

pub fn list_of(v: Vec<RtValue>) -> RtValue {
    RtValue::List(Arc::new(Mutex::new(v)))
}

/// `dims` = liste d'ints > 0 → Vec<usize>.
pub fn dims_of(d: &RtValue) -> Result<Vec<usize>, String> {
    let RtValue::List(d) = d else {
        return Err("dims = liste d'ints > 0".into());
    };
    let ds: Vec<usize> = d
        .lock()
        .unwrap()
        .iter()
        .filter_map(|v| match v {
            RtValue::Int(i) if *i > 0 => Some(*i as usize),
            _ => None,
        })
        .collect();
    if ds.is_empty() {
        return Err("dims vide".into());
    }
    Ok(ds)
}

/// Liste imbriquée de `fill` de forme `dims`.
pub fn build(dims: &[usize], fill: RtValue) -> RtValue {
    if dims.len() == 1 {
        return RtValue::List(Arc::new(Mutex::new(vec![fill; dims[0]])));
    }
    list_of((0..dims[0]).map(|_| build(&dims[1..], fill.clone())).collect())
}

/// Forme d'une liste imbriquée : `[len, len0, len00…]`.
pub fn shape(t: &RtValue) -> Vec<usize> {
    let mut out = Vec::new();
    let mut cur = t.clone();
    while let RtValue::List(l) = cur {
        let g = l.lock().unwrap();
        out.push(g.len());
        match g.first() {
            Some(v) => cur = v.clone(),
            None => break,
        }
    }
    out
}

/// `t[i][j]…` — indices négatifs ajustés comme Juv.
pub fn get_in(t: &RtValue, ix: &Arc<Mutex<Vec<RtValue>>>) -> Result<RtValue, String> {
    let mut cur = t.clone();
    for i in ix.lock().unwrap().iter() {
        let next = match (&cur, i) {
            (RtValue::List(l), RtValue::Int(i)) => {
                let g = l.lock().unwrap();
                let n = g.len() as i64;
                let ii = if *i < 0 { i + n } else { *i };
                g.get(ii as usize).cloned().ok_or("n_get : indice hors limites")?
            }
            _ => return Err("n_get : index int sur liste attendu".into()),
        };
        cur = next;
    }
    Ok(cur)
}

/// `t[i][j]… = v` — mutation en place (la vue reste partagée).
pub fn set_in(t: &RtValue, ix: &Arc<Mutex<Vec<RtValue>>>, v: RtValue) -> Result<RtValue, String> {
    let idx = ix.lock().unwrap();
    let mut cur = t.clone();
    for i in idx.iter().take(idx.len().saturating_sub(1)) {
        let one = Arc::new(Mutex::new(vec![i.clone()]));
        cur = match get_in(&cur, &one)? {
            l @ RtValue::List(_) => l,
            _ => return Err("n_set : profondeur non liste".into()),
        };
    }
    let (RtValue::List(l), Some(RtValue::Int(i))) = (&cur, idx.last()) else {
        return Err("n_set : index final int attendu".into());
    };
    let mut g = l.lock().unwrap();
    let n = g.len() as i64;
    let ii = if *i < 0 { i + n } else { *i };
    if ii < 0 || ii >= n {
        return Err("n_set : indice hors limites".into());
    }
    g[ii as usize] = v;
    Ok(RtValue::None)
}

pub fn num(v: &RtValue) -> Option<f64> {
    match v {
        RtValue::Int(i) => Some(*i as f64),
        RtValue::Float(f) => Some(*f),
        _ => None,
    }
}

pub fn num_vec(t: &RtValue) -> Option<Vec<f64>> {
    let RtValue::List(l) = t else { return None };
    l.lock().unwrap().iter().map(num).collect()
}

/// Aplatissement récursif complet ; `None` si une feuille n'est
/// pas numérique (le palier CPU garde alors les erreurs exactes).
pub fn flat(t: &RtValue) -> Option<Vec<f64>> {
    match t {
        RtValue::List(l) => {
            let mut out = Vec::new();
            for v in l.lock().unwrap().iter() {
                out.extend(flat(v)?);
            }
            Some(out)
        }
        _ => num(t).map(|x| vec![x]),
    }
}

/// Reconstruit la liste imbriquée de forme `dims` depuis des
/// feuilles `Float` (parité `ew` : feuilles toujours Float).
pub fn build_v(dims: &[usize], v: Vec<f64>) -> RtValue {
    fn mk(dims: &[usize], it: &mut std::vec::IntoIter<f64>) -> RtValue {
        if dims.len() == 1 {
            return list_of(it.take(dims[0]).map(RtValue::Float).collect());
        }
        list_of((0..dims[0]).map(|_| mk(&dims[1..], it)).collect())
    }
    mk(dims, &mut v.into_iter())
}
