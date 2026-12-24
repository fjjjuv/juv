//! Helpers de `vmc::C` (émission d'ops, slots, globales) —
//! split from `vmf.rs` (150-line rule).

use crate::env::Env;
use crate::value::Value;
use crate::vm::Instr;
use juv_gsp::{Graph, NodeId, NodeKind};

impl crate::vmc::C {
    /// Emits an op tagged with `cur` (the compiled node's span) —
    /// `locs` stays index-parallel to `ops`, peephole included.
    pub fn emit(&mut self, i: Instr) -> u32 {
        self.ops.push(i);
        self.locs.push(self.cur);
        (self.ops.len() - 1) as u32
    }
    /// Writes the target of an emitted jump (Jmp/JmpIf*/Next).
    pub fn patch(&mut self, at: u32, to: u32) {
        match &mut self.ops[at as usize] {
            Instr::Jmp(t) | Instr::JmpIfF(t) | Instr::Next(_, t)
            | Instr::NextG(_, t) => *t = to,
            _ => unreachable!(),
        }
    }
    pub fn pos(&self) -> u32 {
        self.ops.len() as u32
    }
    /// Stmt yielding `Flow::Normal(None)` in last position of the fn
    /// (Assign, boucles, index/attr/unpack/assert…) → rend none.
    pub fn endv(&mut self, last: bool) {
        if last {
            self.emit(Instr::Push(Value::None));
            self.emit(Instr::Ret);
        }
    }
    /// Local slot: new if the name doesn't exist in `home`
    /// (else = global → fn not compilable).
    pub fn slot(&mut self, n: &str, home: &Env) -> Option<u16> {
        if let Some(s) = self.slots.get(n) {
            return Some(*s);
        }
        if home.get(n).is_some() {
            return None;
        }
        let s = self.used;
        self.used += 1;
        self.slots.insert(n.to_string(), s);
        Some(s)
    }
    /// Variable store: local slot (fn) or `StoreG` (top).
    pub fn store_var(&mut self, n: &str, home: &Env) -> Option<()> {
        if self.is_top {
            let g = self.glob(n);
            self.emit(Instr::StoreG(g));
            Some(())
        } else {
            let s = self.slot(n, home)?;
            self.emit(Instr::Store(s));
            Some(())
        }
    }
    /// Index stable d'un nom de global (table `names` du code).
    pub fn glob(&mut self, n: &str) -> u16 {
        if let Some(i) = self.names.iter().position(|m| m == n) {
            return i as u16;
        }
        self.names.push(n.to_string());
        (self.names.len() - 1) as u16
    }

    /// Literal `range(..)` in a `for` → lazy args
    /// (`Some`); `None` if `range` is redefined or args exotic.
    pub fn range_call(
        &mut self,
        g: &Graph,
        home: &Env,
        iter: NodeId,
    ) -> Option<Vec<NodeId>> {
        let NodeKind::Call { func, args } = g.kind(iter) else {
            return None;
        };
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
            Some(args.clone())
        } else {
            None
        }
    }
}
