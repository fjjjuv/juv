//! Crystal-native call path: marshal args → C call → write-back
//! → decode. `Ok(None)` = deopt (caller continues interpreted).

use super::*;
use crate::value::FnDef;

mod decode;
mod marshal;
mod marshal2;
mod writeback;

pub(crate) fn try_native(
    fd: &FnDef,
    args: &[Value],
    line: u32,
) -> Result<Option<Value>, EvalError> {
    let Some((kinds, ret)) = juv_cgen::native_sig(&fd.name) else {
        return Ok(None);
    };
    if kinds.len() != args.len() {
        return Ok(None);
    }
            // `[err|len|cap|data]` buffers — `spills` keeps them
            // alive; `lists` = (arg, spill) for write-back;
            // `grow` = extra capacity requested by `err=2`
            // (push beyond cap → grown buffer, call replayed —
            // safe since Juv lists are only written on success).
            let mut grow = vec![0usize; args.len()];
            let mut attempt = 0usize;
            // Outside the loop: the returned buffer (`r` = ptr) must
            // stay alive until the return is decoded. `cstrs`
            // keeps str params' `char*` alive during the call.
            let mut spills: Vec<Vec<i64>> = Vec::new();
            let mut cstrs: Vec<std::ffi::CString> = Vec::new();
            let r = 'native: loop {
                attempt += 1;
                spills.clear();
                cstrs.clear();
                let mut lists: Vec<(usize, usize)> = Vec::new();
                let mut bits = Vec::with_capacity(args.len());
                let ok = args
                    .iter()
                    .zip(kinds.iter())
                    .enumerate()
                    .all(|(ai, (v, k))| {
                        marshal::one(
                            v, k, ai, &mut bits, &mut spills,
                            &mut cstrs, &mut lists, &grow,
                            &fd.name, line,
                        )
                    });
                if !ok {
                    break 'native None;
                }
                let Some(r) = juv_cgen::native_call(&fd.name, &bits)
                else {
                    break 'native None;
                };
                match lists.iter().find_map(|&(ai, si)| {
                    match spills[si][0] {
                        0 => None,
                        e => Some((ai, e)),
                    }
                }) {
                    Some((ai, 1)) => {
                        let m = if matches!(
                            kinds[ai],
                            juv_cgen::Ty::DII
                                | juv_cgen::Ty::DIF
                                | juv_cgen::Ty::DSI
                                | juv_cgen::Ty::DSF
                        ) {
                            juv_rt::terr!("missing key (native code)", "clé absente (code natif)")
                        } else {
                            juv_rt::terr!("index out of bounds (native code)", "index hors limites (code natif)")
                        };
                        return Err(EvalError::new(m, line));
                    }
                    Some((ai, 2)) if attempt < 3 => {
                        grow[ai] = grow[ai] * 8 + 128;
                        continue 'native;
                    }
                    Some((_, 2)) => {
                        return Err(EvalError::new(
                            "push : capacité du buffer natif dépassée",
                            line,
                        ));
                    }
                    _ => {}
                }
                // Native contracts (M6): the C code set `juv_err`
                // (3 = `requires`, 4 = `ensures`) before returning.
                match juv_cgen::last_err() {
                    0 => {}
                    3 => {
                        return Err(EvalError::new(
                            juv_rt::terr!(
                                "'requires' contract violated in '{}' (native code)", "contrat 'requires' violé dans '{}' (code natif)",
                                fd.name
                            ),
                            line,
                        ));
                    }
                    4 => {
                        return Err(EvalError::new(
                            juv_rt::terr!(
                                "'ensures' contract violated in '{}' (native code)", "contrat 'ensures' violé dans '{}' (code natif)",
                                fd.name
                            ),
                            line,
                        ));
                    }
                    5 => {
                        return Err(EvalError::new(
                            "débordement i64 (neg) (code natif)",
                            line,
                        ));
                    }
                    7 => {
                        return Err(EvalError::new(
                            juv_rt::terr!("out of memory (native code)", "mémoire insuffisante (code natif)"),
                            line,
                        ));
                    }
                    9 => {
                        return Err(EvalError::new(
                            juv_rt::terr!("recursion too deep (max 5000) (native code)", "récursion trop profonde (max 5000) (code natif)"),
                            line,
                        ));
                    }
                    _ => {}
                }
                writeback::run(&lists, args, &kinds, &spills);
                break 'native Some(r);
            };
    if let Some(r) = r {
        return Ok(Some(decode::ret(r, &ret, line)?));
    }
    Ok(None)
}
