//! Tenseurs n-dim (M8 v0) — listes imbriquées Int/Float Juv ;
//! `n_add`/`n_mul` élément par élément (+ broadcast scalaire),
//! `n_dot` = produit scalaire / matmul 2-D, `n_shape`/`n_get`/`n_set`
//! introspection, `n_tensor(dims[,fill])` constructeur.
//! Helpers de parcours dans `tensaux.rs`.

use crate::rt_value::RtValue;
use crate::tensaux as tx;
use std::sync::RwLock;

pub const T_FNS: &[&str] = &[
    "n_tensor", "n_shape", "n_get", "n_set", "n_add", "n_mul", "n_dot",
];

/// Noyaux f64 + sondes injectés par `juv_eval` (GPU Vulkan via
/// `juv_cgen::gpu`) — `None` = CPU.
pub type GpuFns = (
    fn(&[f64], &[f64], bool) -> Option<Vec<f64>>, // ew
    fn() -> bool,                                  // probe
    fn() -> Option<String>,                        // device
    fn(&[f64], usize, usize, &[f64], usize) -> Option<Vec<f64>>, // mm
);
static THOOK: RwLock<Option<GpuFns>> = RwLock::new(None);

pub const GPU_FNS: &[&str] = &["gpu_probe", "gpu_device"];

pub fn set_thook(fns: GpuFns) {
    *THOOK.write().unwrap() = Some(fns);
}
fn thook() -> Option<fn(&[f64], &[f64], bool) -> Option<Vec<f64>>> {
    THOOK.read().unwrap().map(|t| t.0)
}

pub fn call_gpu(name: &str, _args: &[RtValue]) -> Result<RtValue, String> {
    let hk = THOOK.read().unwrap();
    match (name, hk.as_ref()) {
        ("gpu_probe", Some(f)) => Ok(RtValue::Bool(f.1())),
        ("gpu_device", Some(f)) => Ok(match f.2() {
            Some(d) => RtValue::Str(d.into()),
            None => RtValue::None,
        }),
        _ => Ok(match name {
            "gpu_probe" => RtValue::Bool(false),
            _ => RtValue::None,
        }),
    }
}

/// Tenseurs `List` de même forme → flatten → hook → reshape ;
/// `None` = le palier `ew` CPU garde la sémantique (erreurs,
/// ragged, broadcast scalaire).
fn try_gpu(a: &RtValue, b: &RtValue, mul: bool) -> Option<RtValue> {
    let f = thook()?;
    if !matches!((a, b), (RtValue::List(_), RtValue::List(_))) {
        return None;
    }
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa != sb || sa.is_empty() {
        return None;
    }
    let (fa, fb) = (tx::flat(a)?, tx::flat(b)?);
    if fa.len() != sa.iter().product::<usize>() || fa.len() != fb.len()
        || fa.is_empty()
    {
        return None;
    }
    Some(tx::build_v(&sa, f(&fa, &fb, mul)?))
}

/// Matmul 2-D×2-D (et 1-D = 1×K·K×1) via le hook `mm` — `None`
/// = le palier `dot` CPU garde la sémantique (dims, ragged…).
fn try_gpu_dot(a: &RtValue, b: &RtValue) -> Option<RtValue> {
    let f = THOOK.read().unwrap().map(|t| t.3)?;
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
            let mul = name == "n_mul";
            match try_gpu(a, b, mul) {
                Some(v) => Ok(v),
                None => crate::tensops::ew(a, b, mul),
            }
        }
        "n_dot" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err("n_dot(t, t) attendu".into());
            };
            match try_gpu_dot(a, b) {
                Some(v) => Ok(v),
                None => crate::tensops::dot(a, b),
            }
        }
        _ => Err(format!("builtin inconnu '{name}'")),
    }
}
