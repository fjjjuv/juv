//! VM loop arm (`vm.rs`): Iter/Next/PopIter + containers
//! /objets/effets — retourne `Some(saut)` ou `None` = `pc += 1`.
//! Same semantics as the interpreter (shared helpers).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::{attr_val, index_val, method_val, Ctx};
use crate::eval_stmt::{attr_set, display_value, index_set};
use crate::value::Value;
use crate::vm::{err, Compiled, Fr, Instr};

pub(super) fn misc(
    ctx: &Ctx,
    env: &Env,
    c: &Compiled,
    op: &Instr,
    fr: &mut Fr,
    line: u32,
) -> Result<Option<usize>, EvalError> {
    match op {
        // Iter/IterP/IterRange/Next/NextG/PopIter — machines `for`.
        op @ (Instr::Iter | Instr::IterP | Instr::IterRange(_)
        | Instr::Next(_, _) | Instr::NextG(_, _) | Instr::PopIter) => {
            return crate::vmi::iter_arm(ctx, op, fr, env, c, line);
        }
        // `Interp` — module stmt outside subset → vmg.rs.
        Instr::Interp(id) => crate::vmg::interp(ctx, env, *id, line)?,
        // Unaires → vmops ; fusions peephole (vmx.rs, passe 2) →
        // vmops (same semantics as binop+jump or binop+store).
        op @ (Instr::Neg | Instr::Not | Instr::ToBool | Instr::Dup) => {
            crate::vmops::unary(ctx, env, op, fr, line)?;
        }
        op @ (Instr::CmpJ(..) | Instr::CmpJK(..)
        | Instr::SBin2St(..) | Instr::SBinKSt(..)) => {
            return crate::vmops::fused(ctx, env, op, fr, line);
        }
        Instr::MCall(n, a) => {
            let av = fr.drain(*a as usize);
            let o = fr.pop();
            fr.push(method_val(ctx, env, o, &c.names[*n as usize], av, Vec::new(), line)?);
        }
        Instr::Idx => {
            let (i, o) = (fr.pop(), fr.pop());
            if let Some(v) = crate::dunder::getitem(ctx, env, &o, i.clone(), line)? {
                fr.push(v);
            } else {
                fr.push(index_val(o, i, line)?);
            }
        }
        Instr::IdxSet => {
            let (v, i) = (fr.pop(), fr.pop());
            let t = fr.pop();
            index_set(ctx, env, t, i, v, line)?;
        }
        Instr::List(n) => {
            let v = fr.drain(*n as usize);
            fr.push(Value::list(v));
        }
        Instr::Dict(n) => {
            let v = fr.drain(2 * *n as usize);
            let mut m = std::collections::BTreeMap::new();
            for p in v.chunks_exact(2) {
                let k = juv_rt::RtKey::of(&p[0]).map_err(|e| err(&e, line))?;
                m.insert(k, p[1].clone());
            }
            fr.push(Value::dict(m));
        }
        Instr::SetLit(n) => {
            let v = fr.drain(*n as usize);
            let mut s = std::collections::BTreeSet::new();
            for x in v {
                s.insert(juv_rt::RtKey::of(&x).map_err(|e| err(&e, line))?);
            }
            fr.push(Value::set(s));
        }
        Instr::ToItems(n) => {
            let Value::List(l) = fr.pop() else {
                return Err(err(&juv_rt::terr!("unpacking non-list", "dépaquetage sur non-liste"), line));
            };
            let items = l.lock().unwrap();
            if items.len() != *n as usize {
                return Err(err(
                    juv_rt::terr!("unpacking: {} vars for {} elements", "dépaquetage : {} vars pour {} éléments", n, items.len()),
                    line,
                ));
            }
            fr.v.extend(items.iter().cloned());
        }
        Instr::AttrGet(n) => {
            let o = fr.pop();
            fr.push(attr_val(ctx, o, &c.names[*n as usize], line)?);
        }
        Instr::AttrSet(n) => {
            let (v, o) = (fr.pop(), fr.pop());
            attr_set(ctx, o, &c.names[*n as usize], v, line)?;
        }
        Instr::AssertChk(m) => {
            let d = if *m {
                format!(" : {}", fr.pop())
            } else {
                String::new()
            };
            if !fr.pop().truthy() {
                return Err(err(format!("assertion échouée{d}"), line));
            }
        }
        Instr::RaiseOp => {
            let v = fr.pop();
            let mut e = EvalError::raised(v.clone(), line);
            if matches!(v, Value::Object(_)) {
                e.msg = display_value(ctx, env, &v, line)
                    .unwrap_or_else(|_| format!("{v}"));
            }
            return Err(e);
        }
        Instr::YieldOp => {
            ctx.rt.push_yield(fr.pop());
        }
        Instr::Prop => {
            let v = fr.pop();
            if matches!(v, Value::None) {
                return Err(EvalError::propagate_none(line));
            }
            fr.push(v);
        }
        Instr::FStrN(n) => {
            let v = fr.drain(*n as usize);
            let mut s = String::new();
            for p in v {
                match p {
                    Value::Str(x) => s.push_str(&x),
                    o => s.push_str(&display_value(ctx, env, &o, line)?),
                }
            }
            fr.push(Value::Str(s));
        }
        _ => return Err(err(&juv_rt::terr!("unknown VM instruction", "instruction VM inconnue"), line)),
    }
    Ok(None)
}
