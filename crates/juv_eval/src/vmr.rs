//! Bras « conteneurs/objets/effets » de la boucle VM (`vm.rs`) :
//! MCall/Idx/IdxSet/List/Dict/SetLit/ToItems/AttrGet/AttrSet/
//! AssertChk/RaiseOp/YieldOp/Prop/FStrN — retourne `Some(saut)`
//! (jamais ici) ou `None` = `pc += 1`. Mêmes sémantiques que
//! l'interpréteur : helpers value-level partagés (`index_val`,
//! `method_val`, `attr_val`, `index_set`, `attr_set`).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::{attr_val, index_val, method_val, Ctx};
use crate::eval_stmt::{attr_set, display_value, index_set};
use crate::value::Value;
use crate::vm::{err, Compiled, Instr};

pub(super) fn misc(
    ctx: &Ctx,
    env: &Env,
    c: &Compiled,
    op: &Instr,
    st: &mut Vec<Value>,
    locals: &mut [Value],
    line: u32,
) -> Result<Option<usize>, EvalError> {
    let _ = locals; // pas de bras local ici (Store/Next dans vm.rs)
    match op {
        Instr::MCall(n, a) => {
            let av: Vec<Value> = st.drain(st.len() - *a as usize..).collect();
            let o = st.pop().unwrap_or(Value::None);
            let v = method_val(ctx, env, o, &c.names[*n as usize], av, Vec::new(), line)?;
            st.push(v);
        }
        Instr::Idx => {
            let (i, o) = (st.pop().unwrap_or(Value::None), st.pop().unwrap_or(Value::None));
            st.push(index_val(o, i, line)?);
        }
        Instr::IdxSet => {
            let (v, i) = (st.pop().unwrap_or(Value::None), st.pop().unwrap_or(Value::None));
            let t = st.pop().unwrap_or(Value::None);
            index_set(t, i, v, line)?;
        }
        Instr::List(n) => {
            let v: Vec<Value> = st.drain(st.len() - *n as usize..).collect();
            st.push(Value::list(v));
        }
        Instr::Dict(n) => {
            let v: Vec<Value> = st.drain(st.len() - 2 * *n as usize..).collect();
            let mut m = std::collections::BTreeMap::new();
            for p in v.chunks_exact(2) {
                let k = juv_rt::RtKey::of(&p[0]).map_err(|e| err(&e, line))?;
                m.insert(k, p[1].clone());
            }
            st.push(Value::dict(m));
        }
        Instr::SetLit(n) => {
            let v: Vec<Value> = st.drain(st.len() - *n as usize..).collect();
            let mut s = std::collections::BTreeSet::new();
            for x in v {
                s.insert(juv_rt::RtKey::of(&x).map_err(|e| err(&e, line))?);
            }
            st.push(Value::set(s));
        }
        Instr::ToItems(n) => {
            let Value::List(l) = st.pop().unwrap_or(Value::None) else {
                return Err(err("dépaquetage sur non-liste", line));
            };
            let items = l.lock().unwrap();
            if items.len() != *n as usize {
                return Err(err(
                    format!("dépaquetage : {} vars pour {} éléments", n, items.len()),
                    line,
                ));
            }
            st.extend(items.iter().cloned());
        }
        Instr::AttrGet(n) => {
            let o = st.pop().unwrap_or(Value::None);
            st.push(attr_val(ctx, o, &c.names[*n as usize], line)?);
        }
        Instr::AttrSet(n) => {
            let (v, o) = (st.pop().unwrap_or(Value::None), st.pop().unwrap_or(Value::None));
            attr_set(ctx, o, &c.names[*n as usize], v, line)?;
        }
        Instr::AssertChk(m) => {
            let d = if *m {
                format!(" : {}", st.pop().unwrap_or(Value::None))
            } else {
                String::new()
            };
            if !st.pop().unwrap_or(Value::None).truthy() {
                return Err(err(format!("assertion échouée{d}"), line));
            }
        }
        Instr::RaiseOp => {
            let v = st.pop().unwrap_or(Value::None);
            let mut e = EvalError::raised(v.clone(), line);
            if matches!(v, Value::Object(_)) {
                e.msg = display_value(ctx, env, &v, line)
                    .unwrap_or_else(|_| format!("{v}"));
            }
            return Err(e);
        }
        Instr::YieldOp => {
            ctx.rt.push_yield(st.pop().unwrap_or(Value::None));
        }
        Instr::Prop => {
            let v = st.pop().unwrap_or(Value::None);
            if matches!(v, Value::None) {
                return Err(EvalError::propagate_none(line));
            }
            st.push(v);
        }
        Instr::FStrN(n) => {
            let v: Vec<Value> = st.drain(st.len() - *n as usize..).collect();
            let mut s = String::new();
            for p in v {
                match p {
                    Value::Str(x) => s.push_str(&x),
                    o => s.push_str(&display_value(ctx, env, &o, line)?),
                }
            }
            st.push(Value::Str(s));
        }
        _ => return Err(err("instruction VM inconnue", line)),
    }
    Ok(None)
}
