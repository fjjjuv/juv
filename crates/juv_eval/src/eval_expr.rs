//! Expression evaluation — this is where causality lives (I-5).
//!
//! `Binary { lhs, rhs }`: lhs and rhs are **causally independent**
//! → if the budget allows, rhs goes to another thread while
//! the current one evaluates lhs. Zero annotations, derived parallelism.

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_stmt::call_fn;
use crate::value::{FnDef, Value};
use crate::{try_take_slot, ParSlot};
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_syntax::{BinOp, UnOp};

/// Evaluation context: graph + fn table + frozen
/// global resolution map (lock-free reads under parallelism).
pub struct Ctx<'a> {
    pub g: &'a Graph,
    pub fns: &'a [FnDef],
    /// name → value for fns/builtins: lock-free resolution.
    pub resolve: &'a std::collections::HashMap<String, Value>,
    /// Roots of imported modules + cache of their envs.
    pub rt: &'a crate::rt::Rt,
}

/// Evaluates an expression (NodeId) in a scope — timed
/// wrapper (I-2: cost learned in real ns, under `juv trace`
/// only; otherwise = one atomic load).
pub fn eval_expr(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Value, EvalError> {
    let t0 = crate::traces::cost_start();
    let r = eval_inner(ctx, env, id);
    crate::traces::cost_end(id, t0);
    // D1 diagnostics — error created with line only (or none):
    // fill `col`/`file` (and `line` when 0) from this node. Runs
    // at EVERY recursion level — the innermost frame wins, so
    // positions land on the true site, `return Err` exits too.
    r.map_err(|mut e| {
        crate::error::patch_loc(&mut e, ctx.g.get(id).span);
        e
    })
}

fn eval_inner(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Value, EvalError> {
    let node = ctx.g.get(id);
    match &node.kind {
        NodeKind::Int(v) => Ok(Value::Int(*v)),
        NodeKind::Float(b) => Ok(Value::Float(f64::from_bits(*b))),
        NodeKind::Str(s) => Ok(Value::Str(s.clone())),
        NodeKind::Bool(b) => Ok(Value::Bool(*b)),
        NodeKind::NoneLit => Ok(Value::None),
        NodeKind::Ident(name) => env
            .get(name) // locals + parent chain (params first!)
            .or_else(|| ctx.resolve.get(name).cloned()) // builtins/fns pré-liées
            .ok_or_else(|| {
                // D1 — position + "did you mean" over the full
                // visible namespace (scope vars + fns + builtins).
                let cands = name_candidates(ctx, env);
                let e = EvalError::at(
                    juv_rt::terr!("unknown name '{name}'", "nom inconnu '{name}'"),
                    node.span,
                );
                match crate::suggest::closest(name, cands.iter().map(String::as_str)) {
                    Some(c) => e.with_hint(crate::suggest::did_you_mean(&c)),
                    None => e,
                }
            }),
        NodeKind::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for i in items {
                // `[a, *xs, b]` — un Spread splice ses éléments
                // (and captures the middle slice as a pattern).
                if let NodeKind::Spread(e) = ctx.g.kind(*i) {
                    match eval_expr(ctx, env, *e)? {
                        Value::List(l) => {
                            out.extend(l.lock().unwrap().iter().cloned())
                        }
                        Value::Set(s) => {
                            out.extend(
                                s.lock().unwrap().iter().map(|k| k.to_value()),
                            )
                        }
                        v => {
                            return Err(EvalError::new(
                                juv_rt::terr!("* splat expects a list/set, got {}", "* éclaté attend une liste/set, trouvé {}", v.type_name()),
                                node.line,
                            ))
                        }
                    }
                } else {
                    out.push(eval_expr(ctx, env, *i)?);
                }
            }
            Ok(Value::list(out))
        }
        NodeKind::Dict(pairs) => {
            let mut m = std::collections::BTreeMap::new();
            for (k, v) in pairs {
                let key = eval_expr(ctx, env, *k)?;
                let rk = juv_rt::RtKey::of(&key)
                    .map_err(|e| err(&e, node.line))?;
                m.insert(rk, eval_expr(ctx, env, *v)?);
            }
            Ok(Value::dict(m))
        }
        NodeKind::Set(items) => {
            let mut s = std::collections::BTreeSet::new();
            for i in items {
                let v = eval_expr(ctx, env, *i)?;
                s.insert(
                    juv_rt::RtKey::of(&v).map_err(|e| err(&e, node.line))?,
                );
            }
            Ok(Value::set(s))
        }
        NodeKind::Index { obj, index } => eval_index(ctx, env, *obj, *index, node.line),
        NodeKind::Slice { obj, lo, hi, step } => crate::eval_slice::eval_slice(
            ctx, env, *obj, *lo, *hi, *step, node.line,
        ),
        NodeKind::FStr(parts) => {
            let mut s = String::new();
            for p in parts {
                match ctx.g.kind(*p) {
                    NodeKind::Str(lit) => s.push_str(lit),
                    _ => {
                        let v = eval_expr(ctx, env, *p)?;
                        s.push_str(&crate::eval_stmt::display_value(
                            ctx, env, &v, node.line,
                        )?)
                    }
                }
            }
            Ok(Value::Str(s))
        }
        NodeKind::Unary { op, operand } => {
            let v = eval_expr(ctx, env, *operand)?;
            match UnOp::try_from(*op).map_err(|_| err("op unaire ?", node.line))? {
                UnOp::Neg => neg(v, node.line),
                UnOp::Not => Ok(Value::Bool(!v.truthy())),
            }
        }
        NodeKind::Binary { op, lhs, rhs } => eval_binary(ctx, env, *op, *lhs, *rhs, node.line),
        NodeKind::Call { func, args } => eval_call(ctx, env, *func, args, node.line),
        NodeKind::Ternary { cond, then, else_ } => {
            if eval_expr(ctx, env, *cond)?.truthy() {
                eval_expr(ctx, env, *then)
            } else {
                eval_expr(ctx, env, *else_)
            }
        }
        NodeKind::CmpChain { first, ops } => eval_cmp_chain(ctx, env, *first, ops, node.line),
        NodeKind::LComp { expr, vars, iter, cond } => crate::eval_comp::eval_lcomp(
            ctx, env, *expr, vars, *iter, *cond, node.line,
        ),
        NodeKind::DComp { k, v, vars, iter, cond } => crate::eval_comp::eval_dcomp(
            ctx, env, *k, *v, vars, *iter, *cond, node.line,
        ),
        NodeKind::SComp { expr, vars, iter, cond } => crate::eval_comp::eval_scomp(
            ctx, env, *expr, vars, *iter, *cond, node.line,
        ),
        // `e?` — none → propagation sentinel (early none
        // return of the enclosing function), else value of e
        NodeKind::Propagate(e) => {
            match eval_expr(ctx, env, *e)? {
                Value::None => Err(EvalError::propagate_none(node.line)),
                v => Ok(v),
            }
        }
        NodeKind::Attr { obj, name } => {
            let o = eval_expr(ctx, env, *obj)?;
            attr_val(ctx, o, name, node.line)
        }
        NodeKind::MethodCall { obj, name, args } => {
            eval_method_call(ctx, env, *obj, name, args, node.line)
        }
        // `lambda p: e` → closure : capture l'env COURANT (portée
        // lexical), indexed in the registry.
        NodeKind::Lambda { params, body } => {
            let i = ctx.rt.closure_register(crate::closures::ClosureDef {
                params: params.clone(),
                body: crate::closures::ClosureBody::Lambda(*body),
                env: env.clone(),
            });
            Ok(Value::Closure(i))
        }
        _ => Err(err(&juv_rt::terr!("node not evaluable as expression", "nœud non évaluable en expression"), node.line)),
    }
}

/// `o.name` on value — shared interpreter/VM (E2).
pub(crate) fn attr_val(
    ctx: &Ctx,
    o: Value,
    name: &str,
    line: u32,
) -> Result<Value, EvalError> {
    match o {
        Value::Module(i) => ctx
            .rt
            .env_of(i)
            .and_then(|m| m.get(name))
            .ok_or_else(|| err(&juv_rt::terr!("module has no member '{name}'", "module sans membre '{name}'"), line)),
        Value::Object(i) => crate::eval_class::obj_member(ctx, i, name, line),
        Value::Class(i) => ctx
            .rt
            .class_env(i)
            .and_then(|c| c.get_local(name))
            .ok_or_else(|| err(&juv_rt::terr!("class has no member '{name}'", "classe sans membre '{name}'"), line)),
        other => crate::fobj::attr_get(&other, name, line).unwrap_or_else(|| {
            Err(err(
                &juv_rt::terr!("attribute on non-module ({})", "attribut sur non-module ({})", other.type_name()),
                line,
            ))
        }),
    }
}

/// Causal core: sequential short-circuits, else parallel attempt.
fn eval_binary(
    ctx: &Ctx,
    env: &Env,
    op: u8,
    lhs: NodeId,
    rhs: NodeId,
    line: u32,
) -> Result<Value, EvalError> {
    let op = BinOp::try_from(op).map_err(|_| err("op binaire ?", line))?;
    match op {
        BinOp::And => {
            let l = eval_expr(ctx, env, lhs)?;
            if !l.truthy() {
                return Ok(Value::Bool(false));
            }
            Ok(Value::Bool(eval_expr(ctx, env, rhs)?.truthy()))
        }
        BinOp::Or => {
            let l = eval_expr(ctx, env, lhs)?;
            if l.truthy() {
                return Ok(Value::Bool(true));
            }
            Ok(Value::Bool(eval_expr(ctx, env, rhs)?.truthy()))
        }
        _ => {
            // Indépendance causale → parallélisme opportuniste, mais
            // only if the work justifies it: both branches
            // must contain a call (avoids the atomic CAS on
            // trivial operations — adjacent in memory, the budget's
            // cache line would be contended by all threads).
            let heavy = matches!(ctx.g.kind(lhs), NodeKind::Call { .. })
                || matches!(ctx.g.kind(rhs), NodeKind::Call { .. });
            if heavy {
                if let Some(slot) = try_take_slot() {
                    return eval_par(ctx, env, op, lhs, rhs, line, slot);
                }
            }
            let l = eval_expr(ctx, env, lhs)?;
            let r = eval_expr(ctx, env, rhs)?;
            apply_binop(op, l, r, line)
        }
    }
}

/// Evaluates lhs on the current thread, rhs on a pool worker (M2) —
/// no more fresh thread per branch: workers sleep on a channel.
fn eval_par(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    lhs: NodeId,
    rhs: NodeId,
    line: u32,
    _slot: ParSlot,
) -> Result<Value, EvalError> {
    // Safety: `recv` blocks until the job ends — the
    // captured `ctx`/`env` borrows stay valid throughout.
    // Pool saturated (nested parallel jobs) → rhs evaluated inline,
    // never deadlock by starvation.
    let h = unsafe { crate::pool::submit_scoped(|| eval_expr(ctx, env, rhs)) };
    let Some(h) = h else {
        let l = eval_expr(ctx, env, lhs)?;
        let r = eval_expr(ctx, env, rhs)?;
        return apply_binop(op, l, r, line);
    };
    // An lhs panic would short-circuit the recv → borrows
    // would escape: catch_unwind guarantees the join.
    let l = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        eval_expr(ctx, env, lhs)
    }));
    let r = h.recv().expect("worker du pool mort");
    let l = match l {
        Ok(v) => v,
        Err(p) => std::panic::resume_unwind(p),
    };
    apply_binop(op, l?, r?, line)
}

/// `a < b < c` — each middle operand is evaluated only once
/// (the `rhs` result becomes the next comparison's `lhs`).
fn eval_cmp_chain(
    ctx: &Ctx,
    env: &Env,
    first: NodeId,
    ops: &[(u8, NodeId)],
    line: u32,
) -> Result<Value, EvalError> {
    let mut lhs = eval_expr(ctx, env, first)?;
    for (op, rhs_id) in ops {
        let op = BinOp::try_from(*op).map_err(|_| err("op binaire ?", line))?;
        let rhs = eval_expr(ctx, env, *rhs_id)?;
        if !apply_binop(op, lhs.clone(), rhs.clone(), line)?.truthy() {
            return Ok(Value::Bool(false));
        }
        lhs = rhs;
    }
    Ok(Value::Bool(true))
}

/// `l[i]` — lists and strings; negative indices Python-style.
fn eval_index(
    ctx: &Ctx,
    env: &Env,
    obj: NodeId,
    index: NodeId,
    line: u32,
) -> Result<Value, EvalError> {
    let target = eval_expr(ctx, env, obj)?;
    let idx = eval_expr(ctx, env, index)?;
    index_val(target, idx, line)
}

/// `obj[idx]` on values — shared interpreter/VM (E2).
pub(crate) fn index_val(
    target: Value,
    idx: Value,
    line: u32,
) -> Result<Value, EvalError> {
    // `d[k]` — dict access by hashable key (before int index)
    if let Value::Dict(d) = &target {
        if let Some(r) = crate::fobj::index(&target, &idx, line) {
            return r; // remote object → __getitem__ on the worker
        }
        let k = juv_rt::RtKey::of(&idx).map_err(|e| err(&e, line))?;
        return d
            .lock()
            .unwrap()
            .get(&k)
            .cloned()
            .ok_or_else(|| err(&juv_rt::terr!("key '{k}' not found", "clé '{k}' absente"), line));
    }
    let i = match idx {
        Value::Int(i) => i,
        other => {
            return Err(err(&juv_rt::terr!("index must be int, not {}", "index doit être int, pas {}", other.type_name()), line))
        }
    };
    match target {
        Value::List(l) => {
            let items = l.lock().unwrap();
            let n = items.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(err(&juv_rt::terr!("index {i} out of bounds (len {n})", "index {i} hors limites (len {n})"), line));
            }
            Ok(items[j as usize].clone())
        }
        Value::Str(s) => {
            let chars: Vec<char> = s.chars().collect();
            let n = chars.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(err(&juv_rt::terr!("index {i} out of bounds", "index {i} hors limites"), line));
            }
            Ok(Value::Str(chars[j as usize].to_string()))
        }
        other => Err(err(&juv_rt::terr!("{} not indexable", "{} non indexable", other.type_name()), line)),
    }
}

fn eval_call(
    ctx: &Ctx,
    env: &Env,
    func: NodeId,
    args: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    // `(x := v)` ingested → `__walrus("x", v)`: binds `x` in the
    // current scope and returns `v`. Correct laziness: `x` only
    // takes the value if the expression is actually evaluated.
    if let NodeKind::Ident(n) = ctx.g.kind(func) {
        if n == "__walrus" && args.len() == 2 {
            let NodeKind::Str(name) = ctx.g.kind(args[0]) else {
                return Err(err(&juv_rt::terr!("__walrus: name expected", "__walrus : nom attendu"), line));
            };
            let v = eval_expr(ctx, env, args[1])?;
            env.set(&name.clone(), v.clone());
            return Ok(v);
        }
    }
    let f = eval_expr(ctx, env, func)?;
    let (pos, named) = eval_args(ctx, env, args)?;
    crate::eval_stmt::call_fn_named(ctx, env, f, pos, named, line)
}

/// Evaluates a call's args → (positional, named).
/// `*l` splats an iterable; `x = e` becomes a named argument.
fn eval_args(
    ctx: &Ctx,
    env: &Env,
    args: &[NodeId],
) -> Result<(Vec<Value>, Vec<(String, Value)>), EvalError> {
    let mut pos = Vec::with_capacity(args.len());
    let mut named = Vec::new();
    for a in args {
        match ctx.g.kind(*a) {
            NodeKind::Spread(e) => {
                let v = eval_expr(ctx, env, *e)?;
                for item in
                    crate::eval_stmt::iter_items(&v, ctx.g.get(*e).line, false)?
                {
                    pos.push(item);
                }
            }
            NodeKind::Kwarg { name, value } => {
                named.push((name.clone(), eval_expr(ctx, env, *value)?));
            }
            // `**d` — éclate un dict en arguments nommés
            NodeKind::KwSpread(e) => {
                let v = eval_expr(ctx, env, *e)?;
                let Value::Dict(d) = v else {
                    return Err(EvalError::new(
                        juv_rt::terr!("** expects a dict, got {}", "** attend un dict, reçu {}", v.type_name()),
                        ctx.g.get(*e).line,
                    ));
                };
                for (k, item) in d.lock().unwrap().iter() {
                    let juv_rt::RtKey::Str(s) = k else {
                        return Err(EvalError::new(
                            juv_rt::terr!("**: non-string dict keys", "** : clés du dict non-string"),
                            ctx.g.get(*e).line,
                        ));
                    };
                    named.push((s.clone(), item.clone()));
                }
            }
            _ => pos.push(eval_expr(ctx, env, *a)?),
        }
    }
    Ok((pos, named))
}

/// `e.name(args)` — module → called member; else `name(e, ...)` sugar.
fn eval_method_call(
    ctx: &Ctx,
    env: &Env,
    obj: NodeId,
    name: &str,
    args: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    let o = eval_expr(ctx, env, obj)?;
    let (vals, named) = eval_args(ctx, env, args)?;
    method_val(ctx, env, o, name, vals, named, line)
}

/// `o.name(vals, named)` on values — shared interpreter/VM.
pub(crate) fn method_val(
    ctx: &Ctx,
    env: &Env,
    o: Value,
    name: &str,
    vals: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    if let Value::Module(i) = o {
        // `lib.f(args)` — direct call of the module member
        let f = ctx
            .rt
            .env_of(i)
            .and_then(|m| m.get(name))
            .ok_or_else(|| {
                let e = err(&juv_rt::terr!("module has no member '{name}'", "module sans membre '{name}'"), line);
                let cands = ctx.rt.env_of(i).map(|m| m.names()).unwrap_or_default();
                match crate::suggest::closest(name, cands.iter().map(String::as_str)) {
                    Some(c) => e.with_hint(crate::suggest::did_you_mean(&c)),
                    None => e,
                }
            })?;
        return crate::eval_stmt::call_fn_named(ctx, env, f, vals, named, line);
    }
    if let Value::Object(i) = o {
        // `obj.m(args)` → `classe.m(obj, args)` — méthode liée
        return crate::eval_class::call_method_named(
            ctx, env, i, name, vals, named, line,
        );
    }
    if let Value::Class(i) = o {
        // `C.m(self, args)` — méthode NON liée (idiome "super" :
        // `Animal.init(self, x)` in `Dog.init`)
        let f = crate::eval_class::class_member(ctx, i, name).ok_or_else(|| {
            err(&juv_rt::terr!("class has no method '{name}'", "classe sans méthode '{name}'"), line)
        })?;
        return crate::eval_stmt::call_fn_named(ctx, env, f, vals, named, line);
    }
    if let Some(r) = crate::fobj::call_method(&o, name, &vals, &named, line) {
        return r; // remote handle → worker call (kwargs included)
    }
    if !named.is_empty() {
        return Err(err(&juv_rt::terr!("kwargs on desugared method '{name}'", "kwargs sur la méthode-desucrée '{name}'"), line));
    }
    // Sucre méthode : `xs.push(1)` → `push(xs, 1)`
    let mut all = Vec::with_capacity(vals.len() + 1);
    all.push(o);
    all.extend(vals);
    let f = ctx
        .resolve
        .get(name)
        .cloned()
        .or_else(|| env.get(name))
        .ok_or_else(|| {
            let cands = name_candidates(ctx, env);
            let e = err(&juv_rt::terr!("unknown method/function '{name}'", "méthode/fonction '{name}' inconnue"), line);
            match crate::suggest::closest(name, cands.iter().map(String::as_str)) {
                Some(c) => e.with_hint(crate::suggest::did_you_mean(&c)),
                None => e,
            }
        })?;
    call_fn(ctx, env, f, all, line)
}

fn neg(v: Value, line: u32) -> Result<Value, EvalError> {
    match v {
        Value::Int(i) => i
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| err("débordement i64 (neg)", line)),
        Value::Float(f) => Ok(Value::Float(-f)),
        other => Err(err(&juv_rt::terr!("-{t} not possible", "-{t} impossible", t = other.type_name()), line)),
    }
}

fn err(msg: &str, line: u32) -> EvalError {
    EvalError::new(msg, line)
}

/// Candidate names for "did you mean": every visible binding —
/// scope variables (all parents) + pre-linked fns/builtins.
fn name_candidates(ctx: &Ctx, env: &Env) -> Vec<String> {
    let mut v = env.names();
    v.extend(ctx.resolve.keys().cloned());
    v
}
