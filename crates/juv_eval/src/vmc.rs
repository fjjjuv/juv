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
    /// Corps de MODULE (top-level) : les variables nommées sont
    /// des globales — `store_var` émet `StoreG`, `for` émet `NextG`.
    pub is_top: bool,
    /// Plus haut index de slot jamais alloué (des bindings sont
    /// retirés par le scan rétrograde de `for_compile`).
    pub used: u16,
}

/// Compile la fn `i` si tout son corps tient dans le sous-ensemble.
pub fn compile(ctx: &Ctx, i: u32, home: &Env) -> Option<Compiled> {
    let fd = ctx.fns.get(i as usize)?;
    // Générateurs → interpréteur (YieldOp existe mais l'enrobage
    // `Value::list(yields)` vit dans `call_func`, hors de la VM).
    // `requires:`/`ensures:`/`state:` aussi — contrats exécutés
    // dans `frame`, la VM n'y touche pas.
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
    // Retour implicite : la dernière ExprStmt/Return a déjà émis
    // `Ret` ; sinon la fn rend none.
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
        nslots: c.used,
        names: c.names,
        home: home.clone(),
        ic_gen: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
        ic_val: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
    })
}


impl C {
    pub(crate) fn stmt(&mut self, g: &Graph, id: NodeId, home: &Env, last: bool) -> Option<()> {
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
