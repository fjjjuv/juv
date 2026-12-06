//! Évaluation des expressions — c'est ici que vit la causalité (I-5).
//!
//! `Binary { lhs, rhs }` : lhs et rhs sont **causalement indépendants**
//! → si le budget le permet, rhs part sur un autre thread pendant que
//! le courant évalue lhs. Zéro annotation, parallélisme dérivé.

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_stmt::call_fn;
use crate::value::{FnDef, Value};
use crate::{try_take_slot, ParSlot};
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_syntax::{BinOp, UnOp};

/// Contexte d'évaluation : graphe + table de fonctions + map de
/// résolution globale figée (lectures lock-free sous parallélisme).
pub struct Ctx<'a> {
    pub g: &'a Graph,
    pub fns: &'a [FnDef],
    /// nom → valeur pour fns/builtins : résolution sans verrou.
    pub resolve: &'a std::collections::HashMap<String, Value>,
    /// Racines des modules importés + cache de leurs envs.
    pub rt: &'a crate::rt::Rt,
}

/// Évalue une expression (NodeId) dans un scope — wrapper
/// chronométré (I-2 : coût appris en ns réels, sous `juv trace`
/// uniquement ; sinon = un load atomique).
pub fn eval_expr(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Value, EvalError> {
    let t0 = crate::traces::cost_start();
    let r = eval_inner(ctx, env, id);
    crate::traces::cost_end(id, t0);
    r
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
            .get(name) // locals + chaîne de parents (params d'abord!)
            .or_else(|| ctx.resolve.get(name).cloned()) // builtins/fns pré-liées
            .ok_or_else(|| EvalError::new(format!("nom inconnu '{name}'"), node.line)),
        NodeKind::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for i in items {
                // `[a, *xs, b]` — un Spread splice ses éléments
                // (et capture la tranche du milieu en pattern).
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
                                format!("* éclaté attend une liste/set, trouvé {}", v.type_name()),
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
        // `e?` — none → sentinelle de propagation (retour none anticipé
        // de la fonction englobante), sinon valeur de e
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
        // lexicale), indexée dans le registre.
        NodeKind::Lambda { params, body } => {
            let i = ctx.rt.closure_register(crate::closures::ClosureDef {
                params: params.clone(),
                body: crate::closures::ClosureBody::Lambda(*body),
                env: env.clone(),
            });
            Ok(Value::Closure(i))
        }
        _ => Err(err("nœud non évaluable en expression", node.line)),
    }
}

/// `o.name` sur valeur — partagé interpréteur/VM (E2).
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
            .ok_or_else(|| err(&format!("module sans membre '{name}'"), line)),
        Value::Object(i) => crate::eval_class::obj_member(ctx, i, name, line),
        Value::Class(i) => ctx
            .rt
            .class_env(i)
            .and_then(|c| c.get_local(name))
            .ok_or_else(|| err(&format!("classe sans membre '{name}'"), line)),
        other => crate::fobj::attr_get(&other, name, line).unwrap_or_else(|| {
            Err(err(
                &format!("attribut sur non-module ({})", other.type_name()),
                line,
            ))
        }),
    }
}

/// Cœur causal : court-circuits séquentiels, sinon tentative parallèle.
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
            // seulement si le travail le justifie : les deux branches
            // doivent contenir un appel (évite l'atomic CAS sur les
            // opérations triviales — contiguës en mémoire, la ligne de
            // cache du budget serait disputée par tous les threads).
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

/// Évalue lhs sur le thread courant, rhs sur un worker du pool (M2) —
/// plus de thread neuf par branche : les workers dorment sur un canal.
fn eval_par(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    lhs: NodeId,
    rhs: NodeId,
    line: u32,
    _slot: ParSlot,
) -> Result<Value, EvalError> {
    // Safety : `recv` bloque jusqu'à la fin du job — les emprunts
    // `ctx`/`env` capturés restent valides pendant toute l'exécution.
    // Pool saturé (jobs parallèles imbriqués) → rhs évalué inline,
    // jamais de deadlock par starvation.
    let h = unsafe { crate::pool::submit_scoped(|| eval_expr(ctx, env, rhs)) };
    let Some(h) = h else {
        let l = eval_expr(ctx, env, lhs)?;
        let r = eval_expr(ctx, env, rhs)?;
        return apply_binop(op, l, r, line);
    };
    // Un panic de lhs court-circuiterait le recv → les emprunts
    // échapperaient : catch_unwind garantit le join.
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

/// `a < b < c` — chaque opérande du milieu n'est évaluée qu'une fois
/// (le résultat de `rhs` devient le `lhs` de la comparaison suivante).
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

/// `l[i]` — listes et chaînes ; indices négatifs façon Python.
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

/// `obj[idx]` sur valeurs — partagé interpréteur/VM (E2).
pub(crate) fn index_val(
    target: Value,
    idx: Value,
    line: u32,
) -> Result<Value, EvalError> {
    // `d[k]` — accès dict par clé hachable (avant l'index int)
    if let Value::Dict(d) = &target {
        if let Some(r) = crate::fobj::index(&target, &idx, line) {
            return r; // objet distant → __getitem__ sur le worker
        }
        let k = juv_rt::RtKey::of(&idx).map_err(|e| err(&e, line))?;
        return d
            .lock()
            .unwrap()
            .get(&k)
            .cloned()
            .ok_or_else(|| err(&format!("clé '{k}' absente"), line));
    }
    let i = match idx {
        Value::Int(i) => i,
        other => {
            return Err(err(&format!("index doit être int, pas {}", other.type_name()), line))
        }
    };
    match target {
        Value::List(l) => {
            let items = l.lock().unwrap();
            let n = items.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(err(&format!("index {i} hors limites (len {n})"), line));
            }
            Ok(items[j as usize].clone())
        }
        Value::Str(s) => {
            let chars: Vec<char> = s.chars().collect();
            let n = chars.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(err(&format!("index {i} hors limites"), line));
            }
            Ok(Value::Str(chars[j as usize].to_string()))
        }
        other => Err(err(&format!("{} non indexable", other.type_name()), line)),
    }
}

fn eval_call(
    ctx: &Ctx,
    env: &Env,
    func: NodeId,
    args: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    // `(x := v)` ingéré → `__walrus("x", v)` : lie `x` dans le
    // scope courant et retourne `v`. Paresse correcte : `x` ne
    // prend la valeur que si l'expression est réellement évaluée.
    if let NodeKind::Ident(n) = ctx.g.kind(func) {
        if n == "__walrus" && args.len() == 2 {
            let NodeKind::Str(name) = ctx.g.kind(args[0]) else {
                return Err(err("__walrus : nom attendu", line));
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

/// Évalue les args d'un appel → (positionnels, nommés).
/// `*l` éclate un itérable ; `x = e` devient un argument nommé.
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
                        format!("** attend un dict, reçu {}", v.type_name()),
                        ctx.g.get(*e).line,
                    ));
                };
                for (k, item) in d.lock().unwrap().iter() {
                    let juv_rt::RtKey::Str(s) = k else {
                        return Err(EvalError::new(
                            "** : clés du dict non-string",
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

/// `e.name(args)` — module → membre appelé ; sinon sucre `name(e, ...)`.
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

/// `o.name(vals, named)` sur valeurs — partagé interpréteur/VM.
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
        // `lib.f(args)` — appel direct du membre du module
        let f = ctx
            .rt
            .env_of(i)
            .and_then(|m| m.get(name))
            .ok_or_else(|| err(&format!("module sans membre '{name}'"), line))?;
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
        // `Animal.init(self, x)` dans `Dog.init`)
        let f = crate::eval_class::class_member(ctx, i, name).ok_or_else(|| {
            err(&format!("classe sans méthode '{name}'"), line)
        })?;
        return crate::eval_stmt::call_fn_named(ctx, env, f, vals, named, line);
    }
    if let Some(r) = crate::fobj::call_method(&o, name, &vals, &named, line) {
        return r; // handle distant → appel worker (kwargs inclus)
    }
    if !named.is_empty() {
        return Err(err(&format!("kwargs sur la méthode-desucrée '{name}'"), line));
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
        .ok_or_else(|| err(&format!("méthode/fonction '{name}' inconnue"), line))?;
    call_fn(ctx, env, f, all, line)
}

fn neg(v: Value, line: u32) -> Result<Value, EvalError> {
    match v {
        Value::Int(i) => i
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| err("débordement i64 (neg)", line)),
        Value::Float(f) => Ok(Value::Float(-f)),
        other => Err(err(&format!("-{t} impossible", t = other.type_name()), line)),
    }
}

fn err(msg: &str, line: u32) -> EvalError {
    EvalError::new(msg, line)
}
