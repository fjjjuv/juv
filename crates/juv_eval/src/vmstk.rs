//! Suspended-frame stack (flatten call): `Call` to a compiled
//! fn pushes a record and the dispatch loop continues in
//! place — no more Rust recursion per VM→VM call; `Ret` pops.

use crate::env::Env;
use crate::value::Value;
use crate::vm::{Compiled, Fr, IterSt, MAXD};
use std::borrow::Cow;

/// State of a frame suspended by `Call`.
pub(super) struct Fsv {
    pc: usize,
    cur: &'static Compiled,
    cenv: Env,
    base: usize,
    /// Result position: `truncate(fpos)` on return.
    fpos: usize,
    iters: Vec<IterSt>,
}

/// Call stack — `depth` = VM depth already consumed by
/// frames Rust englobantes (entrée imbriquée interpréteur→VM).
pub(super) struct Frames(pub Vec<Fsv>);

impl Frames {
    /// Total depth would stay under `MAXD` after a `Call`.
    pub(super) fn fits(&self, depth: u32) -> bool {
        depth + self.0.len() as u32 <= MAXD
    }

    /// Suspends the current frame and installs callee `c2`:
    /// `fr`'s base/top switch to `[fpos+1, +nslots)`, fresh iters
    /// for the callee (the caller's go into the record).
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

    /// `Ret`/`TCall→Ret`: pops — result `x` on the caller's
    /// stack at `fpos`, state restored. `None` = top-level return.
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
