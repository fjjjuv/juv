//! Bras de compilation « étendus » de la VM — `vmc.rs`/`vmx.rs`
//! délèguent ici : conteneurs, index/attributs/méthodes, ternaire,
//! assert/raise/yield, unpacking, multi-assign, `seq`.
//! Refuse = `None` → fn à l'interpréteur.

use crate::env::Env;
use crate::vm::Instr;
use crate::vmc::C;
use juv_gsp::{Graph, NodeId, NodeKind};

impl C {
    /// Statements étendus (appelé depuis le catchall de `stmt`).
    pub(crate) fn stmt2(
        &mut self,
        g: &Graph,
        id: NodeId,
        home: &Env,
        last: bool,
    ) -> Option<()> {
        match g.kind(id).clone() {
            NodeKind::IndexAssign { target, index, value } => {
                self.expr(g, target, home)?;
                self.expr(g, index, home)?;
                self.expr(g, value, home)?;
                self.emit(Instr::IdxSet);
                self.endv(last);
            }
            NodeKind::AttrAssign { obj, name, value } => {
                self.expr(g, obj, home)?;
                self.expr(g, value, home)?;
                let n = self.glob(&name);
                self.emit(Instr::AttrSet(n));
                self.endv(last);
            }
            NodeKind::Unpack { names, value } => {
                self.expr(g, value, home)?;
                if names.len() == 1 {
                    let s = self.slot(&names[0], home)?;
                    self.emit(Instr::Store(s));
                } else {
                    self.emit(Instr::ToItems(names.len() as u8));
                    for n in names.iter().rev() {
                        let s = self.slot(n, home)?;
                        self.emit(Instr::Store(s));
                    }
                }
                self.endv(last);
            }
            NodeKind::MultiAssign { names, value, .. } => {
                self.expr(g, value, home)?;
                for (i, n) in names.iter().enumerate() {
                    if i + 1 < names.len() {
                        self.emit(Instr::Dup);
                    }
                    let s = self.slot(n, home)?;
                    self.emit(Instr::Store(s));
                }
                self.endv(last);
            }
            NodeKind::Assert { cond, msg } => {
                self.expr(g, cond, home)?;
                if let Some(m) = msg { self.expr(g, m, home)?; }
                self.emit(Instr::AssertChk(msg.is_some()));
                self.endv(last);
            }
            NodeKind::Raise(e) | NodeKind::Yield(e) => {
                self.expr(g, e, home)?;
                self.emit(if matches!(g.kind(id), NodeKind::Raise(_)) { Instr::RaiseOp } else { Instr::YieldOp });
            }
            NodeKind::Seq { body } => {
                let n = body.len();
                for (k, s) in body.iter().enumerate() {
                    self.stmt(g, *s, home, last && k + 1 == n)?;
                }
            }
            _ => return None,
        }
        Some(())
    }

    /// Expressions étendues (appelé depuis le catchall de `expr`).
    pub(crate) fn expr2(&mut self, g: &Graph, id: NodeId, home: &Env) -> Option<()> {
        match g.kind(id).clone() {
            NodeKind::Ternary { cond, then, else_ } => {
                self.expr(g, cond, home)?;
                let jf = self.emit(Instr::JmpIfF(0));
                self.expr(g, then, home)?;
                let je = self.emit(Instr::Jmp(0));
                self.patch(jf, self.pos());
                self.expr(g, else_, home)?;
                self.patch(je, self.pos());
            }
            NodeKind::List(xs) | NodeKind::Set(xs) => {
                for x in &xs {
                    self.expr(g, *x, home)?;
                }
                let n = xs.len() as u16;
                self.emit(if matches!(g.kind(id), NodeKind::List(_)) { Instr::List(n) } else { Instr::SetLit(n) });
            }
            NodeKind::Dict(ps) => {
                for (k, v) in &ps {
                    self.expr(g, *k, home)?;
                    self.expr(g, *v, home)?;
                }
                self.emit(Instr::Dict(ps.len() as u16));
            }
            NodeKind::Index { obj, index } => {
                self.expr(g, obj, home)?;
                self.expr(g, index, home)?;
                self.emit(Instr::Idx);
            }
            NodeKind::Attr { obj, name } => {
                self.expr(g, obj, home)?;
                let n = self.glob(&name);
                self.emit(Instr::AttrGet(n));
            }
            NodeKind::MethodCall { obj, name, args } => {
                for a in &args {
                    match g.kind(*a) {
                        NodeKind::Spread(_)
                        | NodeKind::Kwarg { .. }
                        | NodeKind::KwSpread(_) => return None,
                        _ => {}
                    }
                }
                self.expr(g, obj, home)?;
                for a in &args {
                    self.expr(g, *a, home)?;
                }
                let n = self.glob(&name);
                self.emit(Instr::MCall(n, args.len() as u8));
            }
            NodeKind::Propagate(e) => {
                self.expr(g, e, home)?;
                self.emit(Instr::Prop);
            }
            NodeKind::FStr(parts) => {
                for p in &parts {
                    self.expr(g, *p, home)?;
                }
                self.emit(Instr::FStrN(parts.len() as u16));
            }
            _ => return None,
        }
        Some(())
    }
}
