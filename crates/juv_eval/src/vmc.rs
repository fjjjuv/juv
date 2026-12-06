//! Compilateur NodeKind → `Vec<Instr>` pour la VM — v0 : consts,
//! locals/LoadG, ops, if/elif/else, while/for+else, break/continue,
//! appels positionnels, return + retour implicite. Le reste →
//! `None` = fn laissée à l'interpréteur.

use crate::env::Env;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{Compiled, Instr};
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::HashMap;

pub(crate) struct C {
    pub ops: Vec<Instr>,
    pub slots: HashMap<String, u16>,
    pub names: Vec<String>,
    /// (breaks à patcher, cible continue)
    pub loops: Vec<(Vec<u32>, u32)>,
}

/// Compile la fn `i` si tout son corps tient dans le sous-ensemble.
pub fn compile(ctx: &Ctx, i: u32, home: &Env) -> Option<Compiled> {
    let fd = ctx.fns.get(i as usize)?;
    if fd.star.is_some() || fd.kw.is_some() || fd.defaults.iter().any(|d| d.is_some()) {
        return None;
    }
    let mut c = C {
        ops: Vec::new(),
        slots: HashMap::new(),
        names: Vec::new(),
        loops: Vec::new(),
    };
    for p in fd.params.iter() {
        c.slots.insert(p.clone(), c.slots.len() as u16);
    }
    let n = fd.body.len();
    for (k, s) in fd.body.iter().enumerate() {
        c.stmt(ctx.g, *s, home, k + 1 == n)?;
    }
    // Retour implicite : la dernière ExprStmt/Return a déjà émis
    // `Ret` ; sinon la fn rend none.
    match fd.body.last().map(|s| ctx.g.kind(*s)) {
        Some(NodeKind::ExprStmt(_)) | Some(NodeKind::Return(_)) => {}
        _ => {
            c.emit(Instr::Push(Value::None));
            c.emit(Instr::Ret);
        }
    }
    if c.slots.len() > u16::MAX as usize {
        return None;
    }
    C::peephole(&mut c.ops);
    Some(Compiled {
        ops: c.ops,
        nslots: c.slots.len() as u16,
        names: c.names,
    })
}


impl C {
    pub fn emit(&mut self, i: Instr) -> u32 {
        self.ops.push(i);
        (self.ops.len() - 1) as u32
    }
    /// Écrit la cible d'un saut émis (Jmp/JmpIf*/Next).
    pub fn patch(&mut self, at: u32, to: u32) {
        match &mut self.ops[at as usize] {
            Instr::Jmp(t) | Instr::JmpIfF(t) | Instr::Next(_, t) => {
                *t = to
            }
            _ => unreachable!(),
        }
    }
    pub fn pos(&self) -> u32 {
        self.ops.len() as u32
    }
    /// Slot d'assignation : local nouveau si le nom n'existe pas
    /// dans `home` (sinon = écriture globale → fn non compilable).
    pub fn slot(&mut self, n: &str, home: &Env) -> Option<u16> {
        if let Some(s) = self.slots.get(n) {
            return Some(*s);
        }
        if home.get(n).is_some() {
            return None;
        }
        let s = self.slots.len() as u16;
        self.slots.insert(n.to_string(), s);
        Some(s)
    }
    pub fn glob(&mut self, n: &str) -> u16 {
        if let Some(i) = self.names.iter().position(|m| m == n) {
            return i as u16;
        }
        self.names.push(n.to_string());
        (self.names.len() - 1) as u16
    }

    pub(crate) fn stmt(&mut self, g: &Graph, id: NodeId, home: &Env, last: bool) -> Option<()> {
        match g.kind(id).clone() {
            NodeKind::ExprStmt(e) => {
                self.expr(g, e, home)?;
                self.emit(if last { Instr::Ret } else { Instr::Pop });
            }
            NodeKind::Assign { name, value, .. } => {
                self.expr(g, value, home)?;
                let s = self.slot(&name, home)?;
                self.emit(Instr::Store(s));
            }
            NodeKind::Return(e) => {
                // `return f(args)` positionnel → `TCall` : la frame
                // courante est réutilisée — TCO réelle en VM.
                if let NodeKind::Call { func, args } = g.kind(e) {
                    if args.iter().all(|a| {
                        !matches!(
                            g.kind(*a),
                            NodeKind::Spread(_) | NodeKind::Kwarg { .. } | NodeKind::KwSpread(_)
                        )
                    }) {
                        self.expr(g, *func, home)?;
                        for a in args {
                            self.expr(g, *a, home)?;
                        }
                        self.emit(Instr::TCall(args.len() as u8));
                        return Some(());
                    }
                }
                self.expr(g, e, home)?;
                self.emit(Instr::Ret);
            }
            NodeKind::Pass => {}
            NodeKind::Break => {
                let j = self.emit(Instr::Jmp(0));
                self.loops.last_mut()?.0.push(j);
            }
            NodeKind::Continue => {
                let t = self.loops.last()?.1;
                self.emit(Instr::Jmp(t));
            }
            NodeKind::If { .. } | NodeKind::While { .. } | NodeKind::For { .. } => {
                if !self.ctrl(g, id, home)? {
                    return None;
                }
            }
            // Bras étendus (index/unpack/assert/raise/seq…) — vmw.
            _ => self.stmt2(g, id, home, last)?,
        }
        Some(())
    }
}
