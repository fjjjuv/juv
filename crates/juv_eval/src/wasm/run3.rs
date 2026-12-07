//! API instance (T2) — `wasm_read`/`wasm_write` (mémoire
//! exposée) et `wasm_setg` (globales importées). `with` =
//! instanciation paresseuse + application sur l'`Inst` cachée.

use super::bin::V;
use super::run::Inst;
use super::run2::inst;
use crate::error::EvalError;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// Registre `wasm_setg` : (fichier, nom) → valeur de global
/// importée — consultée à l'instanciation.
pub(crate) static GLOBALS: OnceLock<
    Mutex<BTreeMap<(String, String), V>>> = OnceLock::new();

/// `wasm_setg("f.wasm", "nom", int|float)` — valeur d'une
/// globale importée (avant instanciation) ou écriture directe
/// dans l'instance vivante.
pub fn set_global(path: &str, n: &str, v: &Value, line: u32)
    -> Result<Value, EvalError>
{
    let g = match v {
        Value::Int(i) => V::I32(*i as i32),
        Value::Float(f) => V::F64(*f),
        _ => {
            return Err(EvalError::new(
                "wasm_setg : valeur numérique attendue", line))
        }
    };
    let k = (path.to_string(), n.to_string());
    GLOBALS.get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock().unwrap().insert(k, g);
    // Instance vivante ? → écriture dans `globs[i]` (i = rang
    // dans `gimps`) — sinon la valeur attendra l'instanciation.
    if let Some(map) = super::run::INSTS.get() {
        let mut map = map.lock().unwrap();
        if let Some(st) = map.get_mut(path) {
            let Some(i) = st.m.gimps.iter().position(|g| g.1 == n)
            else {
                return Err(EvalError::new(
                    format!("wasm_setg : « {n} » non importée"), line));
            };
            st.globs[i] = g;
        }
    }
    Ok(Value::None)
}

/// Accès mémoire : instancie `path` si besoin, applique `f` à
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

/// `Value` Juv → `V` wasm selon le type param attendu.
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
        _ => return Err("wasm : arg non numérique".into()),
    })
}

/// `wasm_read("f.wasm", off, len)` → `str` (utf8 lossy).
pub fn mem_read(path: &str, off: i64, len: i64, line: u32)
    -> Result<Value, EvalError>
{
    with(path, line, |st| {
        let Some(mem) = st.mems.get(0) else {
            return Err(EvalError::new("wasm_read : mémoire absente", line));
        };
        let (o, l) = (off as usize, len.max(0) as usize);
        let e = o.checked_add(l)
            .filter(|e| *e <= mem.len())
            .ok_or_else(|| EvalError::new(
                "wasm_read : plage hors mémoire", line))?;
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
                "wasm_write : mémoire absente", line));
        };
        if o.checked_add(s.len()).is_none_or(|e| e > mem.len()) {
            return Err(EvalError::new(
                "wasm_write : plage hors mémoire", line));
        }
        mem[o..o + s.len()].copy_from_slice(s.as_bytes());
        Ok(Value::Int(s.len() as i64))
    })
}
