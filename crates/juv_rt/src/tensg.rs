//! Paliers GPU des tenseurs (scindé de `tensns` règle 150) —
//! chaque `try_*` rend `None` quand le hook est absent ou que la
//! forme/dtype ne convient pas : le palier CPU garde alors la
//! sémantique exacte (erreurs, ragged, broadcast scalaire, Int).

use crate::rt_value::RtValue;
use crate::tensaux as tx;

/// Tenseurs `List` de même forme → flatten → hook → reshape ;
/// les tenseurs entièrement `Int` tenant en i32 prennent le fil
/// entier natif (`ew_i32`) avant le fil f64.
pub(crate) fn ew(a: &RtValue, b: &RtValue, mul: bool) -> Option<RtValue> {
    if !matches!((a, b), (RtValue::List(_), RtValue::List(_))) {
        return None;
    }
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa != sb || sa.is_empty() {
        return None;
    }
    if let Some(v) = ew_i32(a, b, mul, &sa) {
        return Some(v);
    }
    let f = super::tensns::hooks()?.0;
    let (fa, fb) = (tx::flat(a)?, tx::flat(b)?);
    if fa.len() != sa.iter().product::<usize>() || fa.len() != fb.len()
        || fa.is_empty()
    {
        return None;
    }
    Some(tx::build_v(&sa, f(&fa, &fb, mul)?))
}

/// Tenseurs **entièrement `Int`** tenant en i32 → shader entier
/// natif ; `None` = le chemin f64 décide. Sortie reconvertie en
/// `Float` via `build_v` : **parité `type()` avec le palier CPU**
/// (`ew` CPU rend toujours des Floats).
fn ew_i32(a: &RtValue, b: &RtValue, mul: bool, sa: &[usize]) -> Option<RtValue> {
    let f = super::tensns::hooks()?.5;
    let (fa, fb) = (crate::tensi32::flat_i32(a)?, crate::tensi32::flat_i32(b)?);
    if fa.len() != sa.iter().product::<usize>() || fa.len() != fb.len()
        || fa.is_empty()
    {
        return None;
    }
    let out = f(&fa, &fb, mul)?;
    Some(tx::build_v(sa, out.iter().map(|x| *x as f64).collect()))
}

/// Matmul 2-D×2-D (et 1-D = 1×K·K×1) via le hook `mm`.
pub(crate) fn dot(a: &RtValue, b: &RtValue) -> Option<RtValue> {
    let f = super::tensns::hooks()?.3;
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    let (m, k, n) = match (sa.len(), sb.len()) {
        (2, 2) if sa[1] == sb[0] => (sa[0], sa[1], sb[1]),
        (1, 1) if sa[0] == sb[0] => (1, sa[0], 1),
        _ => return None,
    };
    let (fa, fb) = (tx::flat(a)?, tx::flat(b)?);
    if fa.len() != m * k || fb.len() != k * n || fa.is_empty() {
        return None;
    }
    let out = f(&fa, m, k, &fb, n)?;
    if sa.len() == 1 {
        return Some(RtValue::Float(*out.first()?));
    }
    Some(tx::build_v(&[m, n], out))
}

/// `Σ t` via la réduction multi-pass GPU (`red`).
pub(crate) fn red(a: &RtValue) -> Option<f64> {
    let f = super::tensns::hooks()?.4;
    let RtValue::List(_) = a else {
        return None;
    };
    let fa = tx::flat(a)?;
    if fa.is_empty() {
        return None;
    }
    f(&fa)
}

/// `o[i] = a[i] OP b[i]` **f32 opt-in** — sortie reconvertie f64
/// (`build_v`), arrondi identique au palier CPU `ew32`.
pub(crate) fn ew32(a: &RtValue, b: &RtValue, mul: bool) -> Option<RtValue> {
    if !matches!((a, b), (RtValue::List(_), RtValue::List(_))) {
        return None;
    }
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa != sb || sa.is_empty() {
        return None;
    }
    let f = super::tensns::hooks()?.6;
    let (fa, fb) = (tx::flat(a)?, tx::flat(b)?);
    if fa.len() != sa.iter().product::<usize>() || fa.len() != fb.len()
        || fa.is_empty()
    {
        return None;
    }
    let (fa, fb): (Vec<f32>, Vec<f32>) = (
        fa.iter().map(|x| *x as f32).collect(),
        fb.iter().map(|x| *x as f32).collect(),
    );
    let out = f(&fa, &fb, mul)?;
    Some(tx::build_v(&sa, out.iter().map(|x| *x as f64).collect()))
}

/// `Σ t` f32 opt-in (`red f32`) — sortie f64 (parité CPU `sum32`).
pub(crate) fn red32(a: &RtValue) -> Option<f64> {
    let f = super::tensns::hooks()?.7;
    let RtValue::List(_) = a else {
        return None;
    };
    let fa = tx::flat(a)?;
    if fa.is_empty() {
        return None;
    }
    let fa: Vec<f32> = fa.iter().map(|x| *x as f32).collect();
    f(&fa).map(|v| v as f64)
}
