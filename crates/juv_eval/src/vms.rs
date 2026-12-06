//! Structures de contrôle → sauts (`vmc.rs`) : `if/elif/else`,
//! `while…else`, `for…else` — break/continue patchés ; `break` dans
//! un `for` tombe sur `PopIter` (itérateur dépilé).

use crate::env::Env;
use crate::value::Value;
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
                // `for x in range(a[,b[,s]])` → itérateur paresseux
                // natif (la liste n'est jamais matérialisée) — sauf
                // si `range` est un nom local/global redéfini.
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
                            && args.iter().all(|a| {
                                !matches!(
                                    g.kind(*a),
                                    NodeKind::Spread(_)
                                        | NodeKind::Kwarg { .. }
                                        | NodeKind::KwSpread(_)
                                )
                            })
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
                        self.emit(Instr::Iter);
                    }
                }
                // Multi-var (`for a, b in it`) : l'item va dans un
                // slot temporaire, dépaqueté par `ToItems` + Stores
                // (ordre inverse — la pile sort v_n en premier).
                let tmp = if vars.len() == 1 {
                    self.slot(&vars[0], home)?
                } else {
                    let s = self.slots.len() as u16;
                    self.slots.insert(format!("\0i{}", self.pos()), s);
                    s
                };
                let top = self.pos();
                let next = self.emit(Instr::Next(tmp, 0));
                if vars.len() > 1 {
                    self.emit(Instr::ToItems(vars.len() as u8));
                    for n in vars.iter().rev() {
                        let s = self.slot(n, home)?;
                        self.emit(Instr::Store(s));
                    }
                }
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
