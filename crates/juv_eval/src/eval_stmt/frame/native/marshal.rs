//! Arg marshalling: Juv `Value` → i64 bit-buffer for the native ABI
//! (crystal calls). `false` = deopt (continue interpreted).

use super::*;
use super::marshal2 as m2;

#[allow(clippy::too_many_arguments)]
pub(super) fn one(
    v: &Value,
    k: &juv_cgen::Ty,
    ai: usize,
    bits: &mut Vec<i64>,
    spills: &mut Vec<Vec<i64>>,
    cstrs: &mut Vec<std::ffi::CString>,
    lists: &mut Vec<(usize, usize)>,
    grow: &[usize],
    fd_name: &str,
    line: u32,
) -> bool {
    use juv_cgen::Ty as T;
    match (v, k) {
                            (Value::Int(i), T::Int) => {
                                bits.push(*i);
                                true
                            }
                            (Value::Bool(b), T::Bool) => {
                                bits.push(*b as i64);
                                true
                            }
                            (Value::Float(f), T::Float) => {
                                bits.push(f.to_bits() as i64);
                                true
                            }
                            (Value::Str(s), T::CStr) => {
                                let Ok(c) =
                                    std::ffi::CString::new(s.as_str())
                                else {
                                    return false; // internal NUL → deopt
                                };
                                cstrs.push(c);
                                bits.push(
                                    cstrs.last().unwrap().as_ptr() as i64,
                                );
                                true
                            }
                            (Value::List(l), T::ListI | T::ListF | T::ListB | T::ListS) => {
                                let want_f = matches!(k, T::ListF);
                                let want_b = matches!(k, T::ListB);
                                let want_s = matches!(k, T::ListS);
                                let it = l.lock().unwrap();
                                let conv = |x: &Value| match x {
                                    Value::Int(i) if !want_f && !want_b && !want_s => {
                                        Some(*i)
                                    }
                                    Value::Float(f) if want_f => {
                                        Some(f.to_bits() as i64)
                                    }
                                    Value::Bool(b) if want_b => {
                                        Some(*b as i64)
                                    }
                                    // `list<str>` : slot = `char*`.
                                    Value::Str(s) if want_s => {
                                        std::ffi::CString::new(s.as_str())
                                            .ok()
                                            .map(|c| {
                                                cstrs.push(c);
                                                cstrs.last().unwrap()
                                                    .as_ptr() as i64
                                            })
                                    }
                                    _ => None,
                                };
                                let Some(data) =
                                    it.iter().map(conv).collect::<Option<Vec<_>>>()
                                else {
                                    return false;
                                };
                                let len = data.len();
                                let cap = len * 2 + 64 + grow[ai];
                                let mut b = Vec::with_capacity(3 + cap);
                                b.push(0);
                                b.push(len as i64);
                                b.push(cap as i64);
                                b.extend(data);
                                lists.push((ai, spills.len()));
                                spills.push(b);
                                bits.push(
                                    spills.last().unwrap().as_ptr() as i64
                                );
                                true
                            }
                            // `set<int>`/`set<str>` — same buffer
                            // `[err|len|cap|data]` (lecture seule :
                            // no write-back or growth).
                            (Value::Set(s), T::SetI | T::SetS) => {
                                let want_s = matches!(k, T::SetS);
                                let it = s.lock().unwrap();
                                let Some(data) = it
                                    .iter()
                                    .map(|x| match x {
                                        juv_rt::RtKey::Int(i) if !want_s => {
                                            Some(*i)
                                        }
                                        juv_rt::RtKey::Str(t) if want_s => {
                                            std::ffi::CString::new(t.as_str())
                                                .ok()
                                                .map(|c| {
                                                    cstrs.push(c);
                                                    cstrs.last().unwrap()
                                                        .as_ptr() as i64
                                                })
                                        }
                                        _ => None,
                                    })
                                    .collect::<Option<Vec<_>>>()
                                else {
                                    return false;
                                };
                                let len = data.len();
                                let mut b = Vec::with_capacity(3 + len);
                                b.push(0);
                                b.push(len as i64);
                                b.push(len as i64);
                                b.extend(data);
                                spills.push(b);
                                bits.push(
                                    spills.last().unwrap().as_ptr() as i64
                                );
                                true
                            }
                            (Value::Dict(d), t)
                                if juv_cgen::dkv(*t).is_some() =>
                            {
                                m2::dict(d, k, ai, bits, spills, cstrs, lists, grow)
                            }
                            // `struct:Nom` — buffer `[err | champs…]`
                            // (ptr passed = base+1 — same index
                            // convention as foreign marshalling).
                            (Value::Dict(d), T::Struct(_)) => {
                                m2::struct_(d, ai, bits, spills, cstrs, lists, fd_name, line)
                            }
                            _ => false,
                        }
}
