//! API instance (T2) — `wasm_read`/`wasm_write` (mémoire
//! exposée) et `wasm_setg` (globales importées). `with` =
//! lazy instantiation + application on the cached `Inst`.

use super::bin::V;
use super::run::Inst;
use super::run2::inst;
use crate::error::EvalError;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// `wasm_setg` registry: (file, name) → imported global value
/// — consulted at instantiation.
pub(crate) static GLOBALS: OnceLock<
    Mutex<BTreeMap<(String, String), V>>> = OnceLock::new();

/// `wasm_setg("f.wasm", "nom", int|float)` — value of an
/// imported global (before instantiation) or direct write
/// in the live instance.
pub fn set_global(path: &str, n: &str, v: &Value, line: u32)
    -> Result<Value, EvalError>
{
    let g = match v {
        Value::Int(i) => V::I32(*i as i32),
        Value::Float(f) => V::F64(*f),
        _ => {
            return Err(EvalError::new(
                juv_rt::terr!("wasm_setg: numeric value expected", "wasm_setg : valeur numérique attendue"), line))
        }
    };
    let k = (path.to_string(), n.to_string());
    GLOBALS.get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock().unwrap().insert(k, g);
    // Live instance? → write into `globs[i]` (i = rank
    // in `gimps`) — else the value awaits instantiation.
    if let Some(map) = super::run::INSTS.get() {
        let mut map = map.lock().unwrap();
        if let Some(st) = map.get_mut(path) {
            let Some(i) = st.m.gimps.iter().position(|g| g.1 == n)
            else {
                return Err(EvalError::new(
                    juv_rt::terr!("wasm_setg: \"{n}\" not imported", "wasm_setg : « {n} » non importée"), line));
            };
            st.globs[i] = g;
        }
    }
    Ok(Value::None)
}

/// Memory access: instantiates `path` if needed, applies `f` to
/// l'`Inst` cachée — `wasm_read`/`wasm_write` (mémoire exposée).
fn with(path: &str, line: u32,
    f: impl FnOnce(&mut Inst) -> Result<Value, EvalError>)
    -> Result<Value, EvalError>
{
    let insts = super::run::INSTS
        .get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = insts.lock().unwrap();
    if !map.contains_key(path) {
        let i = inst(path).map_err(|mut e| {
            e.line = line;
            e
        })?;
        map.insert(path.to_string(), i);
    }
    f(map.get_mut(path).unwrap()).map_err(|mut e| {
        e.line = line;
        e
    })
}

/// Juv `Value` → wasm `V` per the expected param type.
pub fn arg_of(v: &Value, t: u8) -> Result<V, String> {
    Ok(match (t, v) {
        (0x7f, Value::Int(i)) => V::I32(*i as i32),
        (0x7f, Value::Float(f)) => V::I32(*f as i32),
        (0x7f, Value::Bool(b)) => V::I32(*b as i32),
        (0x7e, Value::Int(i)) => V::I64(*i),
        (0x7e, Value::Float(f)) => V::I64(*f as i64),
        (0x7d, Value::Float(f)) => V::F32(*f as f32),
        (0x7d, Value::Int(i)) => V::F32(*i as f32),
        (0x7c, Value::Float(f)) => V::F64(*f),
        (0x7c, Value::Int(i)) => V::F64(*i as f64),
        _ => return Err(juv_rt::terr!("wasm: non-numeric arg", "wasm : arg non numérique")),
    })
}

/// `wasm_read("f.wasm", off, len)` → `str` (utf8 lossy).
pub fn mem_read(path: &str, off: i64, len: i64, line: u32)
    -> Result<Value, EvalError>
{
    with(path, line, |st| {
        let Some(mem) = st.mems.get(0) else {
            return Err(EvalError::new(juv_rt::terr!("wasm_read: missing memory", "wasm_read : mémoire absente"), line));
        };
        let (o, l) = (off as usize, len.max(0) as usize);
        let e = o.checked_add(l)
            .filter(|e| *e <= mem.len())
            .ok_or_else(|| EvalError::new(
                juv_rt::terr!("wasm_read: range out of memory", "wasm_read : plage hors mémoire"), line))?;
        Ok(Value::Str(
            String::from_utf8_lossy(&mem[o..e]).into_owned()))
    })
}

/// `wasm_write("f.wasm", off, s)` → nb d'octets écrits.
pub fn mem_write(path: &str, off: i64, s: &str, line: u32)
    -> Result<Value, EvalError>
{
    with(path, line, |st| {
        let o = off as usize;
        let Some(mem) = st.mems.get_mut(0) else {
            return Err(EvalError::new(
                juv_rt::terr!("wasm_write: missing memory", "wasm_write : mémoire absente"), line));
        };
        if o.checked_add(s.len()).is_none_or(|e| e > mem.len()) {
            return Err(EvalError::new(
                juv_rt::terr!("wasm_write: range out of memory", "wasm_write : plage hors mémoire"), line));
        }
        mem[o..o + s.len()].copy_from_slice(s.as_bytes());
        Ok(Value::Int(s.len() as i64))
    })
}
