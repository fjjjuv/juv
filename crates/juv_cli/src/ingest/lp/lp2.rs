//! `block` — stmts jusqu'à `end`/`else`/`elseif`/`until`/eof.
//! Extrait de `lp.rs` (règle ≤150 lignes) — ré-exporté là-bas.

use super::P;
use juv_eval::json_parse::Json;

/// Stmts until `end`/`else`/`elseif`/`until`/eof (not consumed).
pub(crate) fn block(p: &mut P) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    loop {
        p.semi();
        if p.at_end() {
            return Ok(body);
        }
        body.extend(super::stmt(p)?);
    }
}
