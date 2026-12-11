//! Component Model — section walk (cont. of `comp.rs`):
//! sec 1 core modules → `bin::parse`; sec 2 core instances with
//! **`with`** (fn imports→`wlink` link, globals→value); sec 4
//! composants imbriqués (octets bruts) ; sec 5 instanciation de
//! composant (`with` → `provided`) ; sec 7/8/9 = types/canon/start.
//! `ccall` = `wasm::call` for a `0x0d 0x00 0x01 0x00` binary.

use super::comp::*;
use super::rd::R;
use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

static CCOMP: std::sync::OnceLock<Mutex<BTreeMap<String, Comp>>> =
    std::sync::OnceLock::new();

/// `ccall(path, f, args)` — composant → export → core ou canon.
pub fn ccall(path: &str, f: &str, a: &[Value], wstr: bool)
    -> Result<Json, EvalError>
{
    let m = CCOMP.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = m.lock().unwrap();
    if !map.contains_key(path) {
        map.insert(path.to_string(), parse(path)?);
    }
    let c = map.get(path).unwrap();
    match c.exports.get(f) {
        Some(ExVal::Core((ii, cn))) => {
            let rc = super::wlink::get(*ii).ok_or_else(|| {
                EvalError::new(juv_rt::terr!("component: dead instance", "composant : instance morte"), 0)
            })?;
            let mut st = rc.lock().unwrap();
            super::call::call_st(&mut st, cn, a, wstr)
        }
        Some(ExVal::Func(fi)) => super::comp9::call_func(c, *fi, a)
            .map_err(|e| EvalError::new(e, 0)),
        _ => {
            let ns =
                c.exports.keys().cloned().collect::<Vec<_>>().join(", ");
            Err(EvalError::new(
                juv_rt::terr!("component: missing export \"{f}\" (seen: {ns})", "composant : export « {f} » absent (vus : {ns})"),
                0,
            ))
        }
    }
}

/// `path` (binaire composant) → `Comp` : sections + instances
/// montées + espaces d'index remplis.
pub fn parse(path: &str) -> Result<Comp, EvalError> {
    let b = std::fs::read(path)
        .map_err(|_| EvalError::new(juv_rt::terr!("wasm: \"{path}\" unreadable", "wasm : « {path} » illisible"), 0))?;
    parse_bytes(&b).map_err(|e| EvalError::new(e, 0))
}

pub fn parse_bytes(b: &[u8]) -> Result<Comp, String> {
    parse_prov(b, &Default::default())
}

/// `parse_bytes` + imports pré-fournis (`with` du `instantiate`
/// component — `provided`: name → resolved parent value).
pub fn parse_prov(
    b: &[u8],
    provided: &BTreeMap<String, Prov>,
) -> Result<Comp, String> {
    if b.len() < 8 || b[..4] != [0x00, 0x61, 0x73, 0x6d] {
        return Err(juv_rt::terr!("component: missing magic", "composant : magic absent"));
    }
    if b[4..8] != [0x0d, 0x00, 0x01, 0x00] {
        return Err("composant : layer ≠ composant".into());
    }
    let mut c = Comp::new();
    c.provided = provided.clone();
    let mut r = R::new(&b[8..]);
    while !r.done() {
        let id = r.u8()?;
        let sz = r.u32()? as usize;
        r.need(sz)?;
        let mut s = R::new(&r.b[r.i..r.i + sz]);
        r.i += sz;
        section(&mut c, id, &mut s)
            .map_err(|e| format!("section {id} : {e}"))?;
    }
    Ok(c)
}

fn section(c: &mut Comp, id: u8, s: &mut R) -> Result<(), String> {
    match id {
        0 => {} // custom — ignoré
        1 => c.mods.push(Some(super::bin::parse(s.b)?)),
        2 => super::comp11::core_insts(c, s)?,
        3 => c.note(&juv_rt::terr!("core types (sec 3) out of v0", "core types (sec 3) hors v0")),
        4 => c.comps.push(s.b.to_vec()), // nested: instantiated on demand
        5 => super::comp11::comp_insts(c, s)?,
        6 => super::comp3::aliases(c, s)?,
        7 => super::comp5::types(c, s)?,
        8 => super::comp4::canons(c, s)?,
        9 => super::comp4::start(c, s)?,
        10 => super::comp7::imports(c, s)?,
        11 => super::comp8::exports(c, s)?,
        12 => c.note(&juv_rt::terr!("value (sec 12) out of v0", "value (sec 12) hors v0")),
        _ => c.note(&format!("section inconnue {id}")),
    }
    Ok(())
}
