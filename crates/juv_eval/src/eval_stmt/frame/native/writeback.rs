//! Write-back après l'appel natif : buffers `[err|len|cap|data]`
//! → Juv list/dict (le C a pu écrire len/data in-place).

use super::*;

pub(super) fn run(
    lists: &[(usize, usize)],
    args: &[Value],
    kinds: &[juv_cgen::Ty],
    spills: &[Vec<i64>],
) {
                // Write-back: buffer len/data → Juv list. C may
                // have written beyond the Rust `len` (push) → raw
                // read within the spill's capacity, not `Vec::index`.
                // Dicts : paires entrelacées `[k0,v0,k1,v1,…]` (cap en
                // pairs) — rebuilds the whole `BTreeMap`.
                for &(ai, si) in lists {
                    let b = &spills[si];
                    let cap = b.capacity();
                    let raw = unsafe {
                        std::slice::from_raw_parts(b.as_ptr(), cap)
                    };
                    // `struct:Nom` — buffer `[err | champs…]` :
                    // rewrites each field into the dict (`char*`
                    // str decoded before `cstrs` drops).
                    if let (Value::Dict(d), juv_cgen::Ty::Struct(sn)) =
                        (&args[ai], kinds[ai])
                    {
                        if let Some(fs) = juv_cgen::struct_fields(sn) {
                            let mut it = d.lock().unwrap();
                            for (j, (f, t)) in fs.iter().enumerate() {
                                let slot = raw[1 + j];
                                let v = match t {
                                    juv_cgen::Ty::Float => Value::Float(
                                        f64::from_bits(slot as u64),
                                    ),
                                    juv_cgen::Ty::Bool => {
                                        Value::Bool(slot != 0)
                                    }
                                    // `char*` written by native —
                                    // decoded while `cstrs` lives.
                                    juv_cgen::Ty::CStr => unsafe {
                                        if slot == 0 {
                                            continue;
                                        }
                                        Value::Str(
                                            std::ffi::CStr::from_ptr(
                                                slot as *const _,
                                            )
                                            .to_string_lossy()
                                            .into_owned(),
                                        )
                                    },
                                    _ => Value::Int(slot),
                                };
                                it.insert(juv_rt::RtKey::Str(f.clone()), v);
                            }
                        }
                        continue;
                    }
                    if let Value::Dict(d) = &args[ai] {
                        let val_f = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DIF | juv_cgen::Ty::DSF
                        );
                        let val_s = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DIS | juv_cgen::Ty::DSS
                        );
                        let val_b = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DIB | juv_cgen::Ty::DSB
                        );
                        let key_s = matches!(
                            kinds[ai],
                            juv_cgen::Ty::DSI
                                | juv_cgen::Ty::DSF
                                | juv_cgen::Ty::DSS
                                | juv_cgen::Ty::DSB
                        );
                        let nl =
                            (raw[1].max(0) as usize).min((cap - 3) / 2);
                        let mut it = d.lock().unwrap();
                        it.clear();
                        for j in 0..nl {
                            let k = raw[3 + 2 * j];
                            let v = raw[4 + 2 * j];
                            let key = if key_s {
                                juv_rt::RtKey::Str(unsafe {
                                    std::ffi::CStr::from_ptr(k as *const _)
                                }
                                .to_string_lossy()
                                .into_owned())
                            } else {
                                juv_rt::RtKey::Int(k)
                            };
                            let val = if val_f {
                                Value::Float(f64::from_bits(v as u64))
                            } else if val_s {
                                Value::Str(unsafe {
                                    std::ffi::CStr::from_ptr(
                                        v as *const _,
                                    )
                                }
                                .to_string_lossy()
                                .into_owned())
                            } else if val_b {
                                Value::Bool(v != 0)
                            } else {
                                Value::Int(v)
                            };
                            it.insert(key, val);
                        }
                        continue;
                    }
                    let Value::List(l) = &args[ai] else {
                        continue;
                    };
                    let nl = (raw[1].max(0) as usize).min(cap - 3);
                    let mut it = l.lock().unwrap();
                    it.clear();
                    it.extend((0..nl).map(|j| match kinds[ai] {
                        juv_cgen::Ty::ListF => {
                            Value::Float(f64::from_bits(raw[3 + j] as u64))
                        }
                        juv_cgen::Ty::ListB => Value::Bool(raw[3 + j] != 0),
                        juv_cgen::Ty::ListS => unsafe {
                            Value::Str(
                                std::ffi::CStr::from_ptr(
                                    raw[3 + j] as *const _,
                                )
                                .to_string_lossy()
                                .into_owned(),
                            )
                        },
                        _ => Value::Int(raw[3 + j]),
                    }));
                }
}
