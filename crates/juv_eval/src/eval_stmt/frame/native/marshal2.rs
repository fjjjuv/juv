//! Marshalling des conteneurs : `dict<K,V>` (paires entrelacées)
//! et `struct:Nom` (ffstruct) → buffers natifs.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn dict(
    d: &juv_rt::JuvDict,
    k: &juv_cgen::Ty,
    ai: usize,
    bits: &mut Vec<i64>,
    spills: &mut Vec<Vec<i64>>,
    cstrs: &mut Vec<std::ffi::CString>,
    lists: &mut Vec<(usize, usize)>,
    grow: &[usize],
) -> bool {
    use juv_cgen::Ty as T;
                                let key_s = matches!(
                                    k,
                                    T::DSI | T::DSF | T::DSS | T::DSB
                                );
                                let val_f = matches!(k, T::DIF | T::DSF);
                                let val_s = matches!(k, T::DIS | T::DSS);
                                let val_b = matches!(k, T::DIB | T::DSB);
                                let it = d.lock().unwrap();
                                let Some(data) = it
                                    .iter()
                                    .map(|(kk, vv)| {
                                        let kb = match kk {
                                            juv_rt::RtKey::Int(i) if !key_s => {
                                                Some(*i)
                                            }
                                            juv_rt::RtKey::Str(t) if key_s => {
                                                std::ffi::CString::new(
                                                    t.as_str(),
                                                )
                                                .ok()
                                                .map(|c| {
                                                    cstrs.push(c);
                                                    cstrs.last().unwrap()
                                                        .as_ptr() as i64
                                                })
                                            }
                                            _ => None,
                                        }?;
                                        let vb = match vv {
                                            Value::Int(i)
                                                if !val_f && !val_s && !val_b =>
                                            {
                                                Some(*i)
                                            }
                                            Value::Bool(b) if val_b => {
                                                Some(*b as i64)
                                            }
                                            Value::Float(f) if val_f => {
                                                Some(f.to_bits() as i64)
                                            }
                                            Value::Str(s) if val_s => {
                                                std::ffi::CString::new(
                                                    s.as_str(),
                                                )
                                                .ok()
                                                .map(|c| {
                                                    cstrs.push(c);
                                                    cstrs.last().unwrap()
                                                        .as_ptr() as i64
                                                })
                                            }
                                            _ => None,
                                        }?;
                                        Some([kb, vb])
                                    })
                                    .collect::<Option<Vec<_>>>()
                                else {
                                    return false;
                                };
                                let len = data.len();
                                let cap = len * 2 + 64 + grow[ai];
                                let mut b = Vec::with_capacity(3 + 2 * cap);
                                b.push(0);
                                b.push(len as i64);
                                b.push(cap as i64);
                                for p in data {
                                    b.extend(p);
                                }
                                lists.push((ai, spills.len()));
                                spills.push(b);
                                bits.push(
                                    spills.last().unwrap().as_ptr() as i64
                                );
                                true
}

/// `struct:Nom` — buffer `[err | champs…]` (ptr = base+1,
/// same convention as foreign marshalling).
#[allow(clippy::too_many_arguments)]
pub(super) fn struct_(
    d: &juv_rt::JuvDict,
    ai: usize,
    bits: &mut Vec<i64>,
    spills: &mut Vec<Vec<i64>>,
    cstrs: &mut Vec<std::ffi::CString>,
    lists: &mut Vec<(usize, usize)>,
    fd_name: &str,
    line: u32,
) -> bool {
                                let Ok(fs) = crate::ffstruct::marshal_struct(
                                    fd_name, d, cstrs, line,
                                ) else {
                                    return false;
                                };
                                let mut b = Vec::with_capacity(1 + fs.len());
                                b.push(0);
                                b.extend(fs);
                                lists.push((ai, spills.len()));
                                spills.push(b);
                                bits.push(unsafe {
                                    spills.last().unwrap().as_ptr().add(1)
                                } as i64);
                                true
}
