//! Structures de contrôle → sauts (`vmc.rs`) : `if/elif/else`,
//! `while…else`, `for…else` — break/continue patchés (`break` →
//! `PopIter`, itérateur dépilé).

use crate::env::Env;
use crate::value::Value;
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
                // `for x in range(..)` → paresseux (sauf `range` redéfini).
                let range_args =
                    if let NodeKind::Call { func, args } = g.kind(iter) {
                        let is_range = matches!(
                            g.kind(*func),
                            NodeKind::Ident(n) if n == "range"
                                && !self.slots.contains_key(n.as_str())
                                && !matches!(
                                    home.get("range"),
                                    Some(v) if !matches!(v, Value::Builtin("range"))
                                )
                        );
                        if is_range
                            && !args.is_empty()
                            && args.len() <= 3
                            && args.iter().all(|a| !matches!(g.kind(*a),
                                NodeKind::Spread(_) | NodeKind::Kwarg { .. }
                                    | NodeKind::KwSpread(_)))
                        {
                            Some(args)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                match range_args {
                    Some(args) => {
                        for a in args {
                            self.expr(g, *a, home)?;
                        }
                        self.emit(Instr::IterRange(args.len() as u8));
                    }
                    None => {
                        self.expr(g, iter, home)?;
                        // `for k, v in d` → paires ; `for k in d` → clés.
                        self.emit(if vars.len() > 1 { Instr::IterP } else { Instr::Iter });
                    }
                }
                // Multi-var : item → slot temp puis `ToItems`+Stores.
                // Module top : var de boucle = globale (`NextG`).
                let (next, tmp) = if self.is_top && vars.len() == 1 {
                    let g = self.glob(&vars[0]);
                    (self.emit(Instr::NextG(g, 0)), None)
                } else {
                    let t = if vars.len() == 1 {
                        self.slot(&vars[0], home)?
                    } else {
                        let s = self.slots.len() as u16;
                        self.slots.insert(format!("\0i{}", self.pos()), s);
                        s
                    };
                    (self.emit(Instr::Next(t, 0)), Some(t))
                };
                if vars.len() > 1 {
                    // La paire vit dans `tmp` — la pousser pour
                    // `ToItems` (dépile la pile, pas les slots).
                    self.emit(Instr::Load(tmp.unwrap()));
                    self.emit(Instr::ToItems(vars.len() as u8));
                    for n in vars.iter().rev() {
                        self.store_var(n, home)?;
                    }
                }
                let top = next; // index du Next = cible `continue`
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
                self.endv(last);
            }
            _ => return None,
        }
        Some(true)
    }
}
