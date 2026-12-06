//! Helpers de `vmc::C` (émission d'ops, slots, globales) —
//! scindés de `vmf.rs` (règle des 150 lignes).

use crate::env::Env;
use crate::value::Value;
use crate::vm::Instr;
use juv_gsp::{Graph, NodeId, NodeKind};

impl crate::vmc::C {
    pub fn emit(&mut self, i: Instr) -> u32 {
        self.ops.push(i);
        (self.ops.len() - 1) as u32
    }
    /// Écrit la cible d'un saut émis (Jmp/JmpIf*/Next).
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
    /// Stmt à `Flow::Normal(None)` en dernière position de la fn
    /// (Assign, boucles, index/attr/unpack/assert…) → rend none.
    pub fn endv(&mut self, last: bool) {
        if last {
            self.emit(Instr::Push(Value::None));
            self.emit(Instr::Ret);
        }
    }
    /// Slot local : nouveau si le nom n'existe pas dans `home`
    /// (sinon = globale → fn non compilable).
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
    /// Store d'une variable : slot local (fn) ou `StoreG` (top).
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

    /// `range(..)` littéral dans un `for` → args paresseux
    /// (`Some`); `None` si `range` est redéfini ou args exotiques.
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
