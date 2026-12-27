//! Tenseurs n-dim (M8 v0) — listes imbriquées Int/Float Juv ;
//! element-wise `n_add`/`n_mul` (+ scalar broadcast),
//! `n_dot` = produit scalaire / matmul 2-D, `n_shape`/`n_get`/`n_set`
//! introspection, `n_tensor(dims[,fill])` constructeur.
//! Traversal helpers in `tensaux.rs`.

use crate::rt_value::RtValue;
use crate::tensaux as tx;
use std::sync::RwLock;

pub const T_FNS: &[&str] = &[
    "n_tensor", "n_shape", "n_get", "n_set", "n_add", "n_mul", "n_dot",
    "n_sum", "n_add32", "n_mul32", "n_sum32", "n_add_async",
    "n_mul_async", "n_await", "n_sub", "n_div", "n_pow",
];

/// f64 kernels + probes injected by `juv_eval` (Vulkan GPU via
/// `juv_cgen::gpu`) — `None` = CPU.
pub type GpuFns = (
    fn(&[f64], &[f64], bool) -> Option<Vec<f64>>, // ew
    fn() -> bool,                                  // probe
    fn() -> Option<String>,                        // device
    fn(&[f64], usize, usize, &[f64], usize) -> Option<Vec<f64>>, // mm
    fn(&[f64]) -> Option<f64>,                     // red (Σ multi-pass)
    fn(&[i32], &[i32], bool) -> Option<Vec<i32>>,  // ew i32
    fn(&[f32], &[f32], bool) -> Option<Vec<f32>>,  // ew f32 (opt-in)
    fn(&[f32]) -> Option<f32>,                     // red f32
    fn(&[f64], &[f64], bool) -> Option<u64>,       // ew async → jeton
    fn(u64) -> Option<Vec<f64>>,                   // await jeton → vec
);
static THOOK: RwLock<Option<GpuFns>> = RwLock::new(None);

pub const GPU_FNS: &[&str] = &["gpu_probe", "gpu_device"];

pub fn set_thook(fns: GpuFns) {
    *THOOK.write().unwrap() = Some(fns);
}
/// All hooks (for `tensg` — the fn pointers are `Copy`).
pub(crate) fn hooks() -> Option<GpuFns> {
    *THOOK.read().unwrap()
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

pub fn call_t(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "n_tensor" => {
            let Some(RtValue::List(_)) = args.first() else {
                return Err(crate::terr!("n_tensor(dims[, fill]) expected", "n_tensor(dims[, fill]) attendu"));
            };
            let fill = args.get(1).cloned().unwrap_or(RtValue::Int(0));
            Ok(tx::build(&tx::dims_of(args.first().unwrap())?, fill))
        }
        "n_shape" => {
            let Some(t) = args.first() else {
                return Err(crate::terr!("n_shape(t) expected", "n_shape(t) attendu"));
            };
            Ok(tx::list_of(
                tx::shape(t).iter().map(|d| RtValue::Int(*d as i64)).collect(),
            ))
        }
        "n_get" => {
            let (Some(t), Some(RtValue::List(ix))) = (args.first(), args.get(1))
            else {
                return Err(crate::terr!("n_get(t, [i, j…]) expected", "n_get(t, [i, j…]) attendu"));
            };
            tx::get_in(t, ix)
        }
        "n_set" => {
            let (Some(t), Some(RtValue::List(ix)), Some(v)) =
                (args.first(), args.get(1), args.get(2))
            else {
                return Err(crate::terr!("n_set(t, [i, j…], v) expected", "n_set(t, [i, j…], v) attendu"));
            };
            tx::set_in(t, ix, v.clone())
        }
        "n_add" | "n_mul" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err(crate::terr!("{name}(t, t|scalar) expected", "{name}(t, t|scalaire) attendu"));
            };
            let mul = name == "n_mul";
            match crate::tensg::ew(a, b, mul) {
                Some(v) => Ok(v),
                None => crate::tensops::ew(a, b, mul),
            }
        }
        // `n_sub`/`n_div`/`n_pow` — broadcast élémentaire non
        // commutatif (B19 : vectorisation R, CPU seul — pas de
        // hook GPU pour ces ops).
        "n_sub" | "n_div" | "n_pow" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err(crate::terr!("{name}(t, t|scalar) expected", "{name}(t, t|scalaire) attendu"));
            };
            let op = match name {
                "n_sub" => "-", "n_div" => "/", _ => "^",
            };
            crate::tensops::ew_op(a, b, op)
        }
        "n_dot" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err(crate::terr!("n_dot(t, t) expected", "n_dot(t, t) attendu"));
            };
            match crate::tensg::dot(a, b) {
                Some(v) => Ok(v),
                None => crate::tensops::dot(a, b),
            }
        }
        "n_sum" => {
            let Some(a) = args.first() else {
                return Err(crate::terr!("n_sum(t) expected", "n_sum(t) attendu"));
            };
            match crate::tensg::red(a) {
                Some(v) => Ok(RtValue::Float(v)),
                None => crate::tensops::sum_t(a),
            }
        }
        "n_add32" | "n_mul32" => {
            // Opt-in f32 : résultat arrondi f32→f64 (parité
            // GPU/CPU — `tensf32::ew32` arrondit pareil).
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err(crate::terr!("{name}(t, t) expected", "{name}(t, t) attendu"));
            };
            match crate::tensg::ew32(a, b, name == "n_mul32") {
                Some(v) => Ok(v),
                None => crate::tensf32::ew32(a, b, name == "n_mul32"),
            }
        }
        "n_sum32" => {
            let Some(a) = args.first() else {
                return Err(crate::terr!("n_sum32(t) expected", "n_sum32(t) attendu"));
            };
            match crate::tensg::red32(a) {
                Some(v) => Ok(RtValue::Float(v)),
                None => crate::tensf32::sum32(a),
            }
        }
        "n_add_async" | "n_mul_async" => {
            let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                return Err(crate::terr!("{name}(t, t) expected", "{name}(t, t) attendu"));
            };
            crate::tensj::ew_async(a, b, name == "n_mul_async")
        }
        "n_await" => match args.first() {
            Some(RtValue::Int(h)) => crate::tensj::await_j(*h),
            _ => Err(crate::terr!("n_await(token) expected", "n_await(jeton) attendu")),
        },
        _ => Err(crate::terr!("unknown builtin '{name}'", "builtin inconnu '{name}'")),
    }
}
