//! `call_foreign` — marshalling par kind runtime → ABI i64
//! universelle puis `native_call` (scindé de `foreign.rs` ≤150).
//! Buffers/CString gardés vivants pendant l'appel ; `-> str` copie
//! le `char*` C (mémoire au callee — pas de free ici).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use juv_cgen::Ty;
use std::ffi::{CStr, CString};

/// Appel d'une fn `foreign` : marshalling par kind runtime → i64.
/// `None` = `name` n'est pas une déclaration foreign.
/// `ctx`/`env` servent aux callbacks Juv→C (Func → trampoline).
pub fn call_foreign(
    name: &str,
    args: &[Value],
    line: u32,
    ctx: &Ctx,
    env: &Env,
) -> Option<Result<Value, EvalError>> {
    // I-4 PPS : capacité liée → routé vers l'impl résolue.
    if let Some(r) = crate::caps::call_cap(name, args, line, ctx, env) {
        return Some(r);
    }
    let Some((arity, ret)) = juv_cgen::foreign_sig(name) else {
        // M7 — pas dans le registre C : `python:` ou `node:`.
        if let Some(r) = crate::pybridge::call_py(name, args, line) {
            return Some(r);
        }
        if let Some(r) = crate::jsbridge::call_js(name, args, line, ctx, env) {
            return Some(r);
        }
        return crate::langbridge::call_lang(name, args, &[], line);
    };
    if args.len() != arity {
        return Some(Err(EvalError::new(
            format!("{name} : attendu {arity} args, reçu {}", args.len()),
            line,
        )));
    }
    // Buffers et CString gardés vivants pendant l'appel ; slots
    // de callbacks libérés en fin d'appel (usage synchrone).
    let mut bufs: Vec<Vec<i64>> = Vec::new();
    let mut cstrs: Vec<CString> = Vec::new();
    let mut cbs: Vec<usize> = Vec::new();
    let mut bits = Vec::with_capacity(args.len());
    for a in args {
        match a {
            Value::Int(i) => bits.push(*i),
            Value::Bool(b) => bits.push(*b as i64),
            Value::Float(f) => bits.push(f.to_bits() as i64),
            Value::None => bits.push(0),
            Value::Str(s) => match CString::new(s.as_str()) {
                Ok(c) => {
                    cstrs.push(c);
                    bits.push(cstrs.last().unwrap().as_ptr() as i64);
                }
                Err(_) => {
                    return Some(Err(EvalError::new(
                        format!("{name} : string avec NUL interne"),
                        line,
                    )))
                }
            },
            Value::List(l) => {
                let it = l.lock().unwrap();
                let (all_i, all_f) = (
                    it.iter().all(|x| matches!(x, Value::Int(_))),
                    it.iter().all(|x| matches!(x, Value::Float(_))),
                );
                if !it.is_empty() && !all_i && !all_f {
                    return Some(Err(EvalError::new(
                        format!("{name} : liste non homogène (int/float requis)"),
                        line,
                    )));
                }
                let mut b = Vec::with_capacity(it.len() + 1);
                b.push(it.len() as i64);
                b.extend(it.iter().map(|x| match x {
                    Value::Int(i) => *i,
                    Value::Float(f) => f.to_bits() as i64,
                    _ => 0,
                }));
                bufs.push(b);
                bits.push(bufs.last().unwrap().as_ptr() as i64);
            }
            // Dict → struct déclaré : buffer `i64*` des champs dans
            // l'ordre du layout (passage par pointeur — la fn C doit
            // prendre `T*`/`void*`).
            Value::Dict(d) => match crate::ffstruct::marshal_struct(
                name, d, &mut cstrs, line,
            ) {
                Ok(b) => {
                    bufs.push(b);
                    bits.push(bufs.last().unwrap().as_ptr() as i64);
                }
                Err(e) => return Some(Err(e)),
            },
            Value::Func(_) | Value::Closure(_) => {
                match crate::cb::register(ctx, env, a) {
                    Some((ix, addr)) => {
                        cbs.push(ix);
                        bits.push(addr);
                    }
                    None => {
                        return Some(Err(EvalError::new(
                            format!("{name} : 8 callbacks max"),
                            line,
                        )))
                    }
                }
            }
            other => {
                return Some(Err(EvalError::new(
                    format!("{} : type {} non passable en FFI", name, other.type_name()),
                    line,
                )))
            }
        }
    }
    let r = juv_cgen::native_call(name, &bits).unwrap_or(0);
    for ix in cbs {
        crate::cb::release(ix);
    }
    Some(Ok(match ret {
        Ty::Int => Value::Int(r),
        Ty::Bool => Value::Bool(r != 0),
        Ty::Float => Value::Float(f64::from_bits(r as u64)),
        // `-> str` : copie du char* C (mémoire au callee).
        Ty::CStr => unsafe {
            let p = r as *const std::ffi::c_char;
            if p.is_null() {
                Value::None
            } else {
                Value::Str(CStr::from_ptr(p).to_string_lossy().into_owned())
            }
        },
        // `-> Point` : pointeur `i64*` sur les slots de champs →
        // Dict Juv (layout déclaré par `struct`). Pointeur nul →
        // none ; mémoire au callee.
        Ty::Struct(sn) => match crate::ffstruct::decode_struct(sn, r, line) {
            Ok(v) => v,
            Err(e) => return Some(Err(e)),
        },
        // `-> none` et tout type non passé en retour : `none`.
        _ => Value::None,
    }))
}
