//! Decode the native return: `r` (i64 / buffer ptr) → `Value`.

use super::*;

pub(super) fn ret(r: i64, ret: &juv_cgen::Ty, line: u32) -> Result<Value, EvalError> {
    use juv_cgen::Ty;
    Ok(match ret {
        Ty::Int => Value::Int(r),
        Ty::Bool => Value::Bool(r != 0),
        Ty::Float => Value::Float(f64::from_bits(r as u64)),
        // List return: `r` = `[err|len|cap|data]` buffer ptr.
        t @ (Ty::ListI | Ty::ListF | Ty::ListB | Ty::ListS) => {
            let b = r as *const i64;
            let (err, len, cap) =
                unsafe { (*b, *b.add(1), *b.add(2)) };
            if err != 0 {
                return Err(EvalError::new(
                    juv_rt::terr!("index out of bounds (native code)", "index hors limites (code natif)"),
                    line,
                ));
            }
            let len = len.clamp(0, cap.max(0)) as usize;
            let d = unsafe {
                std::slice::from_raw_parts(b.add(3), len)
            };
            Value::list(
                d.iter()
                    .map(|&v| match t {
            Ty::ListF => {
                Value::Float(f64::from_bits(v as u64))
            }
            Ty::ListB => Value::Bool(v != 0),
            Ty::ListS => unsafe {
                Value::Str(
                    std::ffi::CStr::from_ptr(
                        v as *const _,
                    )
                    .to_string_lossy()
                    .into_owned(),
                )
            },
            _ => Value::Int(v),
                    })
                    .collect(),
            )
        }
        // Retour dict : `r` = ptr `[err|len|cap|k0,v0,…]`
        // (cap en paires) → `BTreeMap` frais.
        t if juv_cgen::dkv(*t).is_some() => {
            let b = r as *const i64;
            let (err, len, cap) =
                unsafe { (*b, *b.add(1), *b.add(2)) };
            if err != 0 {
                return Err(EvalError::new(
                    juv_rt::terr!("missing key (native code)", "clé absente (code natif)"),
                    line,
                ));
            }
            let len =
                (len.clamp(0, cap.max(0)) as usize).min(2048);
            let (ks, vf, vs, vb) = (
                matches!(
                    t,
                    Ty::DSI | Ty::DSF | Ty::DSS | Ty::DSB
                ),
                matches!(t, Ty::DIF | Ty::DSF),
                matches!(t, Ty::DIS | Ty::DSS),
                matches!(t, Ty::DIB | Ty::DSB),
            );
            let mut m = std::collections::BTreeMap::new();
            for j in 0..len {
                let (k, v) = unsafe {
                    (*b.add(3 + 2 * j), *b.add(4 + 2 * j))
                };
                let key = if ks {
                    juv_rt::RtKey::Str(unsafe {
            std::ffi::CStr::from_ptr(
                k as *const _,
            )
                    }
                    .to_string_lossy()
                    .into_owned())
                } else {
                    juv_rt::RtKey::Int(k)
                };
                m.insert(
                    key,
                    if vf {
            Value::Float(f64::from_bits(
                v as u64,
            ))
                    } else if vs {
            Value::Str(unsafe {
                std::ffi::CStr::from_ptr(
                    v as *const _,
                )
            }
            .to_string_lossy()
            .into_owned())
                    } else if vb {
            Value::Bool(v != 0)
                    } else {
            Value::Int(v)
                    },
                );
            }
            Value::dict(m)
        }
        // Retour set : `r` = ptr `[err|len|cap|data]`.
        t @ (Ty::SetI | Ty::SetS) => {
            let b = r as *const i64;
            let (err, len, cap) =
                unsafe { (*b, *b.add(1), *b.add(2)) };
            if err != 0 {
                return Err(EvalError::new(
                    juv_rt::terr!("index out of bounds (native code)", "index hors limites (code natif)"),
                    line,
                ));
            }
            let len =
                (len.clamp(0, cap.max(0)) as usize).min(4096);
            let s = unsafe {
                std::slice::from_raw_parts(b.add(3), len)
            };
            Value::set(
                s.iter()
                    .map(|&v| {
            if *t == Ty::SetS {
                juv_rt::RtKey::Str(unsafe {
                    std::ffi::CStr::from_ptr(
                        v as *const _,
                    )
                }
                .to_string_lossy()
                .into_owned())
            } else {
                juv_rt::RtKey::Int(v)
            }
                    })
                    .collect(),
            )
        }
        // `-> str` : `r` = `char*` → copie en String Juv.
        Ty::CStr => unsafe {
            Value::Str(std::ffi::CStr::from_ptr(r as *const _).to_string_lossy().into_owned())
        },
        _ => Value::None,
    })
}
