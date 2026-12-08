//! Ctl/br/throw — controle de flux (scinde de run2, regle 150).

use super::bin::V;
use super::run::Inst;

/// Label de contrôle : br → `end` (bloc/if) ou `st` (loop).
/// `cs` = clauses `catch` du `try_table` (vide ailleurs).
pub struct Ctl {
    pub lo: bool,
    pub st: usize,
    pub end: usize,
    pub res: usize,
    pub base: usize,
    pub cs: Vec<(u8, u32, u32)>,
}

/// `br l` : dépile l(+1 pour bloc) labels, saute à la cible.
pub fn br(ctl: &mut Vec<Ctl>, vs: &mut Vec<V>, l: u32) -> Result<usize, String> {
    let n = ctl.len();
    if l as usize >= n {
        return Err("wasm : br hors labels".into());
    }
    let (lo, st, end, res, keep) = {
        let c = &ctl[n - 1 - l as usize];
        (c.lo, c.st, c.end, c.res, c.base)
    };
    let take = if lo { 0 } else { res };
    let tail: Vec<V> = vs[vs.len() - take..].to_vec();
    vs.truncate(keep);
    vs.extend(tail);
    if lo {
        ctl.truncate(n - l as usize);
        Ok(st)
    } else {
        ctl.truncate(n - 1 - l as usize);
        Ok(end)
    }
}

/// `throw t` — dépile la charge du tag, déroule vers la clause
/// `catch` la plus profonde → `Some(pc)` ; `Err` non rattrapée.
/// `l` est relatif au try — profondeur absolue `br` = (n-1)-k+l.
pub fn throw(st: &Inst, ctl: &mut Vec<Ctl>, vs: &mut Vec<V>, t: u32)
    -> Result<usize, String>
{
    let ty = st.m.tags[t as usize] as usize;
    let (ps, _) = st.m.tys[ty].clone();
    if vs.len() < ps.len() {
        return Err("wasm : pile courte (throw)".into());
    }
    let pay: Vec<V> = vs.split_off(vs.len() - ps.len());
    let n = ctl.len();
    for (k, f) in ctl.iter().enumerate().rev() {
        if let Some(l) = f.cs.iter()
            .find(|(k, tg, _)| *tg == t || *k == 2)
            .map(|(_, _, l)| *l)
        {
            vs.extend(pay);
            return br(ctl, vs, (n - 1 - k) as u32 + l);
        }
    }
    Err("wasm : exception non rattrapée".into())
}
