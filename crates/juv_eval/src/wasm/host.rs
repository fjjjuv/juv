//! Fonctions hôtes (T2) — dispatch des imports Wasm :
//! `wasi_snapshot_preview1.*` → `host2`, sinon `imps` (Juv).
//! Signature validée par l'arité du type importé.

use super::bin::V;
use super::run::Inst;

/// Dispatch `(mod, name)` importée → résultat unique (arité ≤1).
/// `rt` = type wasm du résultat (0 = aucun) pour les imports Juv.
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
        Ok(None) => Err(format!("wasm : import hôte inconnu « {md}.{nm} »")),
        Err(e) => Err(e),
    }
}
