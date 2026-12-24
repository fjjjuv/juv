//! Expressions → `Instr` for the VM (`vmc.rs`): literals, idents
//! (slot ou global), Binary/Unary, appels (`__walrus` → bind
//! slot/env). Refuse = `None` (fn back to the interpreter).

use crate::env::Env;
use crate::value::Value;
use crate::vm::Instr;
use crate::vmc::C;
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_syntax::UnOp;

impl C {
    /// Expression compile wrapper: `cur` = this expr's span,
    /// restored on exit (the parent's emits keep ITS span).
    pub(crate) fn expr(&mut self, g: &Graph, id: NodeId, home: &Env) -> Option<()> {
        let prev = self.cur;
        self.cur = g.get(id).span;
        let r = self.expr_in(g, id, home);
        self.cur = prev;
        r
    }

    fn expr_in(&mut self, g: &Graph, id: NodeId, home: &Env) -> Option<()> {
        match g.kind(id).clone() {
            NodeKind::Int(v) => {
                self.emit(Instr::Push(Value::Int(v)));
            }
            NodeKind::Float(b) => {
                self.emit(Instr::Push(Value::Float(f64::from_bits(b))));
            }
            NodeKind::Str(s) => {
                self.emit(Instr::Push(Value::Str(s)));
            }
            NodeKind::Bool(b) => {
                self.emit(Instr::Push(Value::Bool(b)));
            }
            NodeKind::NoneLit => {
                self.emit(Instr::Push(Value::None));
            }
            NodeKind::Ident(n) => {
                let i = match self.slots.get(&n) {
                    Some(&s) => Instr::Load(s),
                    None => Instr::LoadG(self.glob(&n)),
                };
                self.emit(i);
            }
            NodeKind::Binary { op, lhs, rhs } => {
                use juv_syntax::BinOp as B;
                match B::try_from(op).ok()? {
                    // lazy `and`/`or` → jumps + ToBool (the
                    // Juv result is always boolean).
                    B::And => {
                        self.expr(g, lhs, home)?;
                        let jf = self.emit(Instr::JmpIfF(0));
                        self.expr(g, rhs, home)?;
                        self.emit(Instr::ToBool);
                        let je = self.emit(Instr::Jmp(0));
                        self.patch(jf, self.pos());
                        self.emit(Instr::Push(Value::Bool(false)));
                        self.patch(je, self.pos());
                    }
                    B::Or => {
                        self.expr(g, lhs, home)?;
                        let jf = self.emit(Instr::JmpIfF(0));
                        self.emit(Instr::Push(Value::Bool(true)));
                        let je = self.emit(Instr::Jmp(0));
                        self.patch(jf, self.pos());
                        self.expr(g, rhs, home)?;
                        self.emit(Instr::ToBool);
                        self.patch(je, self.pos());
                    }
                    o => {
                        self.expr(g, lhs, home)?;
                        self.expr(g, rhs, home)?;
                        self.emit(Instr::Bin(o));
                    }
                }
            }
            NodeKind::Unary { op, operand } => {
                self.expr(g, operand, home)?;
                let i = match UnOp::try_from(op).ok()? {
                    UnOp::Neg => Instr::Neg,
                    UnOp::Not => Instr::Not,
                };
                self.emit(i);
            }
            NodeKind::Call { func, args } => {
                if args.iter().any(|a| {
                    matches!(g.kind(*a), NodeKind::Spread(_)
                        | NodeKind::Kwarg { .. } | NodeKind::KwSpread(_))
                }) {
                    return None;
                }
                // `__walrus("x", v)` (X1) : lie `x`, laisse v.
                if let (NodeKind::Ident(n), [s, v]) = (g.kind(func), args.as_slice()) {
                    if n == "__walrus" {
                        let NodeKind::Str(nm) = g.kind(*s) else { return None };
                        self.expr(g, *v, home)?;
                        if let Some(&sl) = self.slots.get(nm.as_str()) {
                            self.emit(Instr::Dup);
                            self.emit(Instr::Store(sl));
                        } else {
                            let gi = self.glob(&nm);
                            self.emit(Instr::Walrus(gi));
                        }
                        return Some(());
                    }
                }
                for a in std::iter::once(&func).chain(&args) {
                    self.expr(g, *a, home)?;
                }
                self.emit(Instr::Call(args.len() as u8));
            }
            // Ternary/conteneurs/index/attr/fstr — `vmw.rs`.
            _ => self.expr2(g, id, home)?,
        }
        Some(())
    }
}
