//! Compile `for vars in iter: body [else: else_]` — machine
//! d'itération scindée de `vmh.rs` (règle des 150 lignes).

use crate::env::Env;
use crate::vm::Instr;
use juv_gsp::{Graph, NodeId};

impl crate::vmc::C {
    /// `for vars in iter: body [else: else_]` — machine d'itération.
    /// Au top-level un var seul vit en slot si le corps ne peut pas
    /// observer l'env (pas de Call/TCall/Interp ni d'accès `*G` sur
    /// le nom) — la valeur finale est republiée par `StoreG` en
    /// sortie (sortie normale et `break` ont chacun leur copie).
    pub(crate) fn for_compile(
        &mut self,
        g: &Graph,
        home: &Env,
        vars: &[String],
        iter: NodeId,
        body: &[NodeId],
        else_: &[NodeId],
        last: bool,
    ) -> Option<()> {
        match self.range_call(g, home, iter) {
            Some(args) => {
                let n = args.len() as u8;
                for a in args {
                    self.expr(g, a, home)?;
                }
                self.emit(Instr::IterRange(n));
            }
            None => {
                self.expr(g, iter, home)?;
                // `for k, v in d` → paires ; `for k in d` → clés.
                self.emit(if vars.len() > 1 { Instr::IterP } else { Instr::Iter });
            }
        }
        // Corps du `for` (boucle + patch) — rejoué en `NextG` si le
        // candidat slot échoue.
        let emit_body = |c: &mut Self, nx: u32| -> Option<()> {
            c.loops.push((Vec::new(), nx));
            for s in body {
                c.stmt(g, *s, home, false)?;
            }
            c.emit(Instr::Jmp(nx));
            c.patch(nx, c.pos());
            Some(())
        };
        let mut slot_var: Option<(u16, u16)> = None; // (slot, glob)
        let next = if self.is_top && vars.len() == 1 {
            let gx = self.glob(&vars[0]);
            let t = self.used;
            self.used += 1;
            let saved = self.slots.insert(vars[0].clone(), t);
            let (mo, ml) = (self.ops.len(), self.loops.len());
            let nx = self.emit(Instr::Next(t, 0));
            emit_body(self, nx)?;
            let bad = self.ops[mo + 1..].iter().any(|op| match op {
                Instr::Interp(_) | Instr::Call(_) | Instr::TCall(_) => true,
                Instr::StoreG(j) | Instr::NextG(j, _) | Instr::LoadG(j) => {
                    *j == gx
                }
                _ => false,
            });
            if bad {
                self.ops.truncate(mo);
                self.loops.truncate(ml);
            } else {
                slot_var = Some((t, gx));
            }
            match saved {
                Some(s) => {
                    self.slots.insert(vars[0].clone(), s);
                }
                None => {
                    self.slots.remove(&vars[0]);
                }
            }
            if bad {
                let nx = self.emit(Instr::NextG(gx, 0));
                emit_body(self, nx)?;
                nx
            } else {
                nx
            }
        } else {
            let t = if vars.len() == 1 {
                self.slot(&vars[0], home)?
            } else {
                let s = self.used;
                self.used += 1;
                self.slots.insert(format!("\0i{}", self.pos()), s);
                s
            };
            let nx = self.emit(Instr::Next(t, 0));
            if vars.len() > 1 {
                // La paire vit dans `tmp` — la pousser pour
                // `ToItems` (dépile la pile, pas les slots).
                self.emit(Instr::Load(t));
                self.emit(Instr::ToItems(vars.len() as u8));
                for n in vars.iter().rev() {
                    self.store_var(n, home)?;
                }
            }
            emit_body(self, nx)?;
            nx
        };
        let _ = next;
        // `else_` lit `x` publié — la copie devant `PopIter` sert au
        // chemin `break` (qui saute `else_`).
        if let Some((t, gx)) = slot_var {
            self.emit(Instr::Load(t));
            self.emit(Instr::StoreG(gx));
        }
        for s in else_ {
            self.stmt(g, *s, home, false)?;
        }
        let btgt = if let Some((t, gx)) = slot_var {
            let b = self.pos();
            self.emit(Instr::Load(t));
            self.emit(Instr::StoreG(gx));
            b
        } else {
            self.pos()
        };
        self.emit(Instr::PopIter);
        let (bs, _) = self.loops.pop().unwrap();
        for b in bs {
            self.patch(b, btgt);
        }
        self.endv(last);
        Some(())
    }
}
