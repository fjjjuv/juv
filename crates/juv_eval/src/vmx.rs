//! Expressions → `Instr` pour la VM (`vmc.rs`) : littéraux, idents
//! (slot ou global), Binary/Unary, appels (`__walrus` → bind
//! slot/env). Refuse = `None` (fn rendue à l'interpréteur).

use crate::env::Env;
use crate::value::Value;
use crate::vm::Instr;
use crate::vmc::C;
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_syntax::UnOp;

/// Fusionne les motifs de `w` instrs (écrit à la DERNIÈRE
/// position — `Nop` comble, sauts préservés).
fn fuse(ops: &mut [Instr], w: usize, f: impl Fn(&[Instr]) -> Option<Instr>) {
    let mut k = 0usize;
    while k + w <= ops.len() {
        match f(&ops[k..k + w]) {
            Some(i) => {
                for j in k..k + w - 1 {
                    ops[j] = Instr::Nop;
                }
                ops[k + w - 1] = i;
                k += w;
            }
            None => k += 1,
        }
    }
}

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

impl C {
    /// Peephole, 2 passes de `fuse` — la fusion va à la DERNIÈRE
    /// position du motif (`Nop` comble, sauts préservés).
    pub(crate) fn peephole(ops: &mut [Instr]) {
        // `Load/Push/Bin` → SBinK ; `Load/Load/Bin` → SBin2.
        fuse(ops, 3, |w| match w {
            [Instr::Load(s), Instr::Push(Value::Int(v)), Instr::Bin(op)] => Some(Instr::SBinK(*s, *v, *op)),
            [Instr::Load(a), Instr::Load(b), Instr::Bin(op)] => Some(Instr::SBin2(*a, *b, *op)),
            _ => None,
        });
        // `SBin*+JmpIfF` → CmpJ* (cond de boucle en 1 dispatch) ;
        // `SBin*+Store` → SBin*St (`s += i`, `i += 1`).
        use Instr as I;
        fuse(ops, 2, |w| match w {
            [I::SBin2(a, b, o), I::JmpIfF(t)] => Some(I::CmpJ(*a, *b, *o, *t)),
            [I::SBinK(a, v, o), I::JmpIfF(t)] => Some(I::CmpJK(*a, *v, *o, *t)),
            [I::SBin2(a, b, o), I::Store(d)] => Some(I::SBin2St(*a, *b, *o, *d)),
            [I::SBinK(a, v, o), I::Store(d)] => Some(I::SBinKSt(*a, *v, *o, *d)),
            _ => None,
        });
    }
}
