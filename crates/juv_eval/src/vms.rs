//! Structures de contrôle → sauts (`vmc.rs`) : `if/elif/else`,
//! `while…else`, `for…else` — break/continue patchés ; `break` dans
//! un `for` tombe sur `PopIter` (itérateur dépilé).

use crate::env::Env;
use crate::vm::Instr;
use crate::vmc::C;
use juv_gsp::{Graph, NodeId, NodeKind};

impl C {
    /// `true` = émis ; `false`/`None` = non compilable.
    pub(crate) fn ctrl(&mut self, g: &Graph, id: NodeId, home: &Env) -> Option<bool> {
        match g.kind(id).clone() {
            NodeKind::If { arms, else_ } => {
                let mut ends = Vec::new();
                for a in arms {
                    let NodeKind::Arm { cond, body } = g.kind(a).clone() else {
                        return None;
                    };
                    self.expr(g, cond, home)?;
                    let skip = self.emit(Instr::JmpIfF(0));
                    for s in body {
                        self.stmt(g, s, home, false)?;
                    }
                    ends.push(self.emit(Instr::Jmp(0)));
                    self.patch(skip, self.pos());
                }
                for s in else_ {
                    self.stmt(g, s, home, false)?;
                }
                let p = self.pos();
                for e in ends {
                    self.patch(e, p);
                }
            }
            NodeKind::While { cond, body, else_ } => {
                let top = self.pos();
                self.expr(g, cond, home)?;
                let quit = self.emit(Instr::JmpIfF(0));
                self.loops.push((Vec::new(), top));
                for s in body {
                    self.stmt(g, s, home, false)?;
                }
                self.emit(Instr::Jmp(top));
                self.patch(quit, self.pos());
                for s in else_ {
                    self.stmt(g, s, home, false)?;
                }
                let (bs, _) = self.loops.pop().unwrap();
                let p = self.pos();
                for b in bs {
                    self.patch(b, p);
                }
            }
            NodeKind::For { vars, iter, body, else_ } => {
                if vars.len() != 1 {
                    return None;
                }
                self.expr(g, iter, home)?;
                self.emit(Instr::Iter);
                let vs = self.slot(&vars[0], home)?;
                let top = self.pos();
                let next = self.emit(Instr::Next(vs, 0));
                self.loops.push((Vec::new(), top));
                for s in body {
                    self.stmt(g, s, home, false)?;
                }
                self.emit(Instr::Jmp(top));
                self.patch(next, self.pos());
                for s in else_ {
                    self.stmt(g, s, home, false)?;
                }
                // `break` → PopIter puis fin (itérateur dépilé).
                let pi = self.emit(Instr::PopIter);
                let (bs, _) = self.loops.pop().unwrap();
                for b in bs {
                    self.patch(b, pi);
                }
            }
            _ => return None,
        }
        Some(true)
    }
}
