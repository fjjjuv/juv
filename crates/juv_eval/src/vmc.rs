//! NodeKind → `Vec<Instr>` compiler for the VM — v0: consts,
//! locals/LoadG, ops, if/elif/else, while/for+else, break/continue,
//! positional calls, return + implicit return. The rest →
//! `None` = fn left to the interpreter.

use crate::env::Env;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{Compiled, Instr};
use juv_gsp::{Graph, Loc, NodeId, NodeKind};
use std::collections::HashMap;

pub(crate) struct C {
    pub ops: Vec<Instr>,
    /// Source loc of each emitted op — parallel to `ops` (D1).
    pub locs: Vec<Loc>,
    /// Span of the node currently being compiled (set by
    /// `stmt`/`expr` at entry, save/restore semantics).
    pub cur: Loc,
    pub slots: HashMap<String, u16>,
    pub names: Vec<String>,
    /// (breaks to patch, continue target)
    pub loops: Vec<(Vec<u32>, u32)>,
    /// MODULE body (top-level): named variables are globals —
    /// `store_var` emits `StoreG`, `for` emits `NextG`.
    pub is_top: bool,
    /// Highest slot index ever allocated (bindings are removed
    /// by `for_compile`'s retrograde scan).
    pub used: u16,
}

/// Compiles fn `i` if its whole body fits the subset.
pub fn compile(ctx: &Ctx, i: u32, home: &Env) -> Option<Compiled> {
    let fd = ctx.fns.get(i as usize)?;
    // Générateurs → interpréteur (YieldOp existe mais l'enrobage
    // `Value::list(yields)` lives in `call_func`, outside the VM).
    // `requires:`/`ensures:`/`state:` aussi — contrats exécutés
    // in `frame`, the VM doesn't touch it.
    if fd.star.is_some() || fd.kw.is_some() || fd.gen
        || fd.defaults.iter().any(|d| d.is_some())
        || fd.body.iter().any(|s| {
            matches!(ctx.g.kind(*s),
                NodeKind::Requires(_) | NodeKind::Ensures(_) | NodeKind::State(_))
        })
    {
        return None;
    }
    let mut c = C {
        ops: Vec::new(),
        locs: Vec::new(),
        cur: Loc::default(),
        slots: HashMap::new(),
        names: Vec::new(),
        loops: Vec::new(),
        is_top: false,
        used: 0,
    };
    for p in fd.params.iter() {
        c.slots.insert(p.clone(), c.used);
        c.used += 1;
    }
    let n = fd.body.len();
    for (k, s) in fd.body.iter().enumerate() {
        c.stmt(ctx.g, *s, home, k + 1 == n)?;
    }
    // Implicit return: the last ExprStmt/Return already emitted
    // `Ret`; else the fn returns none.
    match fd.body.last().map(|s| ctx.g.kind(*s)) {
        Some(NodeKind::ExprStmt(_)) | Some(NodeKind::Return(_)) => {}
        _ => {
            c.emit(Instr::Push(Value::None));
            c.emit(Instr::Ret);
        }
    }
    if c.used > u16::MAX {
        return None;
    }
    C::peephole(&mut c.ops);
    if std::env::var("JUV_VMDUMP").is_ok() {
        eprintln!("== fn {} slots={:?} nslots={}", fd.name, c.slots, c.used);
        for (i, op) in c.ops.iter().enumerate() {
            eprintln!("  {i:3} {op:?}");
        }
    }
    let n_names = c.names.len();
    Some(Compiled {
        ops: c.ops,
        locs: c.locs,
        nslots: c.used,
        names: c.names,
        home: home.clone(),
        ic_gen: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
        ic_val: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
    })
}


impl C {
    /// Statement compile wrapper: `cur` = the stmt's own span
    /// (save/restore so a parent's emits keep ITS span).
    pub(crate) fn stmt(&mut self, g: &Graph, id: NodeId, home: &Env, last: bool) -> Option<()> {
        let prev = self.cur;
        self.cur = g.get(id).span;
        let r = self.stmt_in(g, id, home, last);
        self.cur = prev;
        r
    }

    fn stmt_in(&mut self, g: &Graph, id: NodeId, home: &Env, last: bool) -> Option<()> {
        match g.kind(id).clone() {
            NodeKind::ExprStmt(e) => {
                self.expr(g, e, home)?;
                self.emit(if last { Instr::Ret } else { Instr::Pop });
            }
            NodeKind::Assign { name, value, .. } => {
                self.expr(g, value, home)?;
                self.store_var(&name, home)?;
                self.endv(last);
            }
            NodeKind::Return(e) => {
                // positional `return f(args)` → `TCall`: the current
                // frame is reused — real TCO in the VM.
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
            NodeKind::Pass => self.endv(last),
            NodeKind::Break => {
                let j = self.emit(Instr::Jmp(0));
                self.loops.last_mut()?.0.push(j);
            }
            NodeKind::Continue => {
                let t = self.loops.last()?.1;
                self.emit(Instr::Jmp(t));
            }
            NodeKind::If { .. } | NodeKind::While { .. } | NodeKind::For { .. } => {
                if !self.ctrl(g, id, home, last)? {
                    return None;
                }
            }
            // Bras étendus (index/unpack/assert/raise/seq…) — vmw.
            _ => self.stmt2(g, id, home, last)?,
        }
        Some(())
    }
}
