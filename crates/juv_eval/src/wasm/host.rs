//! Host functions (T2) — Wasm import dispatch:
//! `wasi_snapshot_preview1.*` → `host2`, else `imps` (Juv).
//! Signature validated by the imported type's arity.

use super::bin::V;
use super::run::Inst;

/// Dispatch `(mod, name)` importée → résultat unique (arité ≤1).
/// `rt` = wasm type of the result (0 = none) for Juv imports.
pub fn call(st: &mut Inst, md: &str, nm: &str, a: &[V], rt: u8)
    -> Result<V, String>
{
    if md == "wasi_snapshot_preview1" {
        if let Some(v) = super::host2::wasi(st, nm, a)? {
            return Ok(v);
        }
    }
    match super::imps::call(st, md, nm, a, rt) {
        Ok(Some(v)) => Ok(v),
        Ok(None) => Err(juv_rt::terr!("wasm: unknown host import \"{md}.{nm}\"", "wasm : import hôte inconnu « {md}.{nm} »")),
        Err(e) => Err(e),
    }
}
