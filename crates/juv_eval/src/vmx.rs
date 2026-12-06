//! Expressions → `Instr` pour la VM (`vmc.rs`) : littéraux, idents
//! (slot ou global), Binary/Unary, appels positionnels. Refuse =
//! `None` (fn rendue à l'interpréteur).

use crate::env::Env;
use crate::value::Value;
use crate::vm::Instr;
use crate::vmc::C;
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_syntax::UnOp;

impl C {
    pub(crate) fn expr(&mut self, g: &Graph, id: NodeId, home: &Env) -> Option<()> {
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
            NodeKind::Ident(n) => match self.slots.get(&n) {
                Some(&s) => {
                    self.emit(Instr::Load(s));
                }
                None => {
                    let g = self.glob(&n);
                    self.emit(Instr::LoadG(g));
                }
            },
            NodeKind::Binary { op, lhs, rhs } => {
                use juv_syntax::BinOp as B;
                match B::try_from(op).ok()? {
                    // `and`/`or` paresseux → sauts + ToBool (le
                    // résultat Juv est toujours booléen).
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
                match UnOp::try_from(op).ok()? {
                    UnOp::Neg => {
                        self.emit(Instr::Neg);
                    }
                    UnOp::Not => {
                        self.emit(Instr::Not);
                    }
                }
            }
            NodeKind::Call { func, args } => {
                for a in &args {
                    match g.kind(*a) {
                        NodeKind::Spread(_)
                        | NodeKind::Kwarg { .. }
                        | NodeKind::KwSpread(_) => return None,
                        _ => {}
                    }
                }
                self.expr(g, func, home)?;
                for a in &args {
                    self.expr(g, *a, home)?;
                }
                self.emit(Instr::Call(args.len() as u8));
            }
            // Ternary/conteneurs/index/attr/mcall/propagate/fstr —
            // `vmw.rs`.
            _ => self.expr2(g, id, home)?,
        }
        Some(())
    }
}

impl C {
    /// Peephole : `[Load s, Push k, Bin op]` → `SBinK`,
    /// `[Load a, Load b, Bin op]` → `SBin2` — positions préservées
    /// (`Nop` comble) pour ne pas casser les sauts.
    pub(crate) fn peephole(ops: &mut [Instr]) {
        let mut k = 0usize;
        while k + 2 < ops.len() {
            let repl = match (&ops[k], &ops[k + 1], &ops[k + 2]) {
                (Instr::Load(s), Instr::Push(Value::Int(v)), Instr::Bin(op)) => {
                    Some(Instr::SBinK(*s, *v, *op))
                }
                (Instr::Load(a), Instr::Load(b), Instr::Bin(op)) => {
                    Some(Instr::SBin2(*a, *b, *op))
                }
                _ => None,
            };
            if let Some(i) = repl {
                ops[k] = i;
                ops[k + 1] = Instr::Nop;
                ops[k + 2] = Instr::Nop;
                k += 3;
            } else {
                k += 1;
            }
        }
    }
}
