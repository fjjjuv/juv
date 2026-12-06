//! Structures de contrôle → sauts (`vmc.rs`) : `if/elif/else`,
//! `while…else`, `for…else` — break/continue patchés (`break` →
//! `PopIter`, itérateur dépilé).

use crate::env::Env;
use crate::vm::Instr;
use crate::vmc::C;
use juv_gsp::{Graph, NodeId, NodeKind};

impl C {
    /// `true` = émis. `last` = stmt en dernière position : `if` le
    /// propage à ses corps ; `while`/`for` → `endv` en sortie.
    pub(crate) fn ctrl(
        &mut self,
        g: &Graph,
        id: NodeId,
        home: &Env,
        last: bool,
    ) -> Option<bool> {
        match g.kind(id).clone() {
            NodeKind::If { arms, else_ } => {
                let mut ends = Vec::new();
                for a in arms {
                    let NodeKind::Arm { cond, body } = g.kind(a).clone() else {
                        return None;
                    };
                    self.expr(g, cond, home)?;
                    let skip = self.emit(Instr::JmpIfF(0));
                    let n = body.len();
                    for (k, s) in body.iter().enumerate() {
                        self.stmt(g, *s, home, last && k + 1 == n)?;
                    }
                    ends.push(self.emit(Instr::Jmp(0)));
                    self.patch(skip, self.pos());
                }
                let n = else_.len();
                for (k, s) in else_.iter().enumerate() {
                    self.stmt(g, *s, home, last && k + 1 == n)?;
                }
                let p = self.pos();
                ends.iter().for_each(|&e| self.patch(e, p));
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
                self.endv(last);
            }
            NodeKind::For { vars, iter, body, else_ } => {
                self.for_compile(g, home, &vars, iter, &body, &else_, last)?;
            }
            _ => return None,
        }
        Some(true)
    }
}
