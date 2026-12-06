//! VM bytecode (E2 suite v0) — fn `Func` → `Vec<Instr>` (vmc.rs),
//! machine à pile ; activée par `juv run --vm`. Hors sous-ensemble
//! → `None` → la fn reste interprétée. `Call` délègue à `call_fn` :
//! une fn compilée peut appeler toute valeur Juv (autre fn VM
//! comprise — récursion native).

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;
use juv_syntax::BinOp;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub enum Instr {
    Push(Value), Load(u16), Store(u16), LoadG(u16), Bin(BinOp), Neg, Not,
    Jmp(u32), JmpIfF(u32), Call(u8), Ret, Pop,
    Iter, Next(u16, u32), PopIter, // Next : (slot var, cible fin de boucle)
}

pub struct Compiled {
    pub ops: Vec<Instr>,
    pub nslots: u16,
    pub names: Vec<String>,
}

static VM: AtomicBool = AtomicBool::new(false);
static CACHE: OnceLock<Mutex<HashMap<u32, Option<Arc<Compiled>>>>> = OnceLock::new();

pub fn set_vm(on: bool) { VM.store(on, Ordering::Relaxed); }
pub fn enabled() -> bool { VM.load(Ordering::Relaxed) }

/// `Func i` via la VM : compilée une fois (cache par index fn),
/// `None` = hors sous-ensemble → l'appelant garde l'interpréteur.
pub fn call_vm(
    ctx: &Ctx,
    i: u32,
    args: &[Value],
    env: &Env,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let c = cache
        .lock()
        .unwrap()
        .entry(i)
        .or_insert_with(|| crate::vmc::compile(ctx, i, env).map(Arc::new))
        .clone()?;
    if args.len() as usize > c.nslots as usize {
        return None;
    }
    Some(run(ctx, env, &c, args, line))
}

fn err(msg: impl Into<String>, line: u32) -> EvalError {
    EvalError::new(msg.into(), line)
}

fn run(ctx: &Ctx, env: &Env, c: &Compiled, args: &[Value], line: u32) -> Result<Value, EvalError> {
    let mut locals = vec![Value::None; c.nslots as usize];
    locals[..args.len()].clone_from_slice(args);
    let mut st: Vec<Value> = Vec::with_capacity(32);
    let mut iters: Vec<(Vec<Value>, usize)> = Vec::new();
    let mut pc = 0usize;
    loop {
        let mut jmp: Option<usize> = None;
        match &c.ops[pc] {
            Instr::Push(v) => st.push(v.clone()),
            Instr::Load(s) => st.push(locals[*s as usize].clone()),
            Instr::Store(s) => locals[*s as usize] = st.pop().unwrap_or(Value::None),
            Instr::LoadG(n) => {
                let nm = &c.names[*n as usize];
                let v = env
                    .get(nm)
                    .or_else(|| ctx.resolve.get(nm).cloned())
                    .ok_or_else(|| err(format!("nom inconnu '{nm}'"), line))?;
                st.push(v);
            }
            Instr::Bin(op) => {
                let r = st.pop().unwrap_or(Value::None);
                let l = st.pop().unwrap_or(Value::None);
                st.push(apply_binop(*op, l, r, line)?);
            }
            Instr::Neg => {
                let v = st.pop().unwrap_or(Value::None);
                let r = match v {
                    Value::Int(i) => Value::Int(i.wrapping_neg()),
                    Value::Float(f) => Value::Float(-f),
                    o => return Err(err(format!("-'x' impossible sur {}", o.type_name()), line)),
                };
                st.push(r);
            }
            Instr::Not => {
                let v = st.pop().unwrap_or(Value::None);
                st.push(Value::Bool(!v.truthy()));
            }
            Instr::Jmp(t) => jmp = Some(*t as usize),
            Instr::JmpIfF(t) => {
                if !st.pop().unwrap_or(Value::None).truthy() {
                    jmp = Some(*t as usize);
                }
            }
            Instr::Call(n) => {
                let argv: Vec<Value> = st.drain(st.len() - *n as usize..).collect();
                let f = st.pop().unwrap_or(Value::None);
                st.push(call_fn(ctx, env, f, argv, line)?);
            }
            Instr::Ret => return Ok(st.pop().unwrap_or(Value::None)),
            Instr::Pop => {
                st.pop();
            }
            Instr::Iter => {
                let v = st.pop().unwrap_or(Value::None);
                let items = match v {
                    Value::List(l) => l.lock().unwrap().clone(),
                    Value::Str(s) => s.chars().map(|c| Value::Str(c.to_string())).collect(),
                    o => return Err(err(format!("{} n'est pas itérable", o.type_name()), line)),
                };
                iters.push((items, 0));
            }
            Instr::Next(slot, end) => {
                let Some((items, ix)) = iters.last_mut() else {
                    return Err(err("itérateur manquant", line));
                };
                if *ix >= items.len() {
                    iters.pop();
                    jmp = Some(*end as usize);
                } else {
                    locals[*slot as usize] = items[*ix].clone();
                    *ix += 1;
                }
            }
            Instr::PopIter => {
                iters.pop();
            }
        }
        pc = jmp.unwrap_or(pc + 1);
    }
}
