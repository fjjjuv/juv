//! Pile de frames suspendues (flatten call) : `Call` vers une fn
//! compilée empile un record et la boucle de dispatch continue en
//! place — plus de récursion Rust par appel VM→VM ; `Ret` dépile.

use crate::env::Env;
use crate::value::Value;
use crate::vm::{Compiled, Fr, IterSt, MAXD};
use std::borrow::Cow;

/// État d'une frame suspendue par `Call`.
pub(super) struct Fsv {
    pc: usize,
    cur: &'static Compiled,
    cenv: Env,
    base: usize,
    /// Position du résultat : `truncate(fpos)` au retour.
    fpos: usize,
    iters: Vec<IterSt>,
}

/// Pile d'appels — `depth` = profondeur VM déjà consommée par les
/// frames Rust englobantes (entrée imbriquée interpréteur→VM).
pub(super) struct Frames(pub Vec<Fsv>);

impl Frames {
    /// La profondeur totale resterait sous `MAXD` après un `Call`.
    pub(super) fn fits(&self, depth: u32) -> bool {
        depth + self.0.len() as u32 <= MAXD
    }

    /// Suspend la frame courante et installe la callee `c2` :
    /// base/top de `fr` basculent sur `[fpos+1, +nslots)`, iters
    /// frais pour la callee (ceux de l'appelant vont au record).
    pub(super) fn call(
        &mut self,
        fr: &mut Fr,
        cur: &'static Compiled,
        cenv: Env,
        pc: usize,
        fpos: usize,
        c2: &'static Compiled,
    ) {
        self.0.push(Fsv {
            pc,
            cur,
            cenv,
            base: fr.base,
            fpos,
            iters: std::mem::take(&mut fr.iters),
        });
        fr.base = fpos + 1;
        fr.top = fpos + 1 + c2.nslots as usize;
    }

    /// `Ret`/`TCall→Ret` : dépile — résultat `x` sur la pile de
    /// l'appelant à `fpos`, état restauré. `None` = retour top-level.
    pub(super) fn ret(
        &mut self,
        fr: &mut Fr,
        x: Value,
    ) -> Option<(&'static Compiled, Cow<'static, Env>, usize)> {
        let f = self.0.pop()?;
        fr.v.truncate(f.fpos);
        fr.regs.truncate(f.fpos);
        fr.push(x);
        fr.base = f.base;
        fr.top = f.base + f.cur.nslots as usize;
        fr.iters = f.iters;
        Some((f.cur, Cow::Owned(f.cenv), f.pc))
    }
}
