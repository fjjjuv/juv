//! POO minimale : `class C:` → `Value::Class` ; `C(args)` →
//! `Value::Object` (constructeur `init`) ; `obj.m()` → méthode avec
//! `self` injecté ; `obj.x` / `obj.x = v` → champs.
//!
//! Une classe = un env (méthodes + attributs de classe). Une instance =
//! (classe, env de champs). `self` est un paramètre comme un autre —
//! convention, pas de magie.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::{eval_expr, Ctx};
use crate::eval_stmt::{call_fn_named, fn_index_of, run_block};
use crate::rt::{ClassDef, ObjectInst};
use crate::value::Value;
use juv_gsp::NodeId;

/// `class C [(Base)]: <body>` — exécute le corps dans un env dédié
/// (méthodes + attributs de classe), enregistre la classe, lie son nom.
pub fn eval_class(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    base: &Option<NodeId>,
    body: &[NodeId],
    line: u32,
) -> Result<(), EvalError> {
    // `class B(A)` — la base doit s'évaluer en une classe
    let base_idx = match base {
        Some(b) => match eval_expr(ctx, env, *b)? {
            Value::Class(i) => Some(i),
            other => {
                return Err(EvalError::new(
                    format!("base non-classe : {}", other.type_name()),
                    line,
                ))
            }
        },
        None => None,
    };
    // Env de classe = enfant de l'env englobant : les méthodes voient
    // le module/scope de définition (`Counter.total` dans `inc`).
    let cenv = env.child();
    // PAS de builtins dans le frame de classe : `get_local` est utilisé
    // par class_member — un builtin local serait pris pour un membre
    // (`str` dunder → récursion infinie). Les builtins restent
    // visibles dans les corps de méthodes via la chaîne de parents.
    // Pré-liage des méthodes (comme un module : resolve → Func + home)
    for &s in body {
        if let juv_gsp::NodeKind::FnDef { name: m, .. } = ctx.g.kind(s) {
            // Résolution PAR NŒUD : plusieurs classes/modules peuvent
            // définir `init` — la map nom→fn ne suffit pas.
            if let Some(i) = fn_index_of(ctx, s) {
                let v = Value::Func(i);
                cenv.set(m, v);
                ctx.rt.set_home(i, &cenv);
            }
        }
    }
    run_block(ctx, &cenv, body)?; // attributs de classe (assigns)
    let idx = ctx.rt.push_class(ClassDef {
        name: name.to_string(),
        env: cenv,
        base: base_idx,
    });
    env.set(name, Value::Class(idx));
    let _ = line;
    Ok(())
}

/// `C(args, x=v)` — nouvelle instance + `init(obj, args)` si défini.
pub fn instantiate(
    ctx: &Ctx,
    env: &Env,
    class_idx: u32,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    if ctx.rt.class_env(class_idx).is_none() {
        return Err(EvalError::new("classe inconnue", line));
    }
    let obj_idx = ctx.rt.push_object(ObjectInst {
        class: class_idx,
        fields: Env::root(),
    });
    let obj = Value::Object(obj_idx);
    if let Some(init) = class_member(ctx, class_idx, "init") {
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(obj.clone());
        all.extend(args);
        call_fn_named(ctx, env, init, all, named, line)?;
    } else if !args.is_empty() || !named.is_empty() {
        let n = ctx.rt.class_name(class_idx).unwrap_or_default();
        return Err(EvalError::new(
            format!("'{n}' sans init n'attend pas d'arguments"),
            line,
        ));
    }
    Ok(obj)
}

/// Membre d'une classe ou de ses bases (lookup MRO linéaire, local).
pub fn class_member(ctx: &Ctx, mut class: u32, name: &str) -> Option<Value> {
    loop {
        if let Some(v) = ctx.rt.class_env(class).and_then(|c| c.get_local(name)) {
            return Some(v);
        }
        match ctx.rt.class_base(class) {
            Some(b) => class = b,
            None => return None,
        }
    }
}

/// Résout `obj.name` → champ d'abord, membre de classe ensuite.
pub fn obj_member(
    ctx: &Ctx,
    obj_idx: u32,
    name: &str,
    line: u32,
) -> Result<Value, EvalError> {
    let (class, fields) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
    if let Some(v) = fields.get_local(name) {
        return Ok(v);
    }
    class_member(ctx, class, name)
        .ok_or_else(|| EvalError::new(format!("objet sans membre '{name}'"), line))
}

/// `obj.m(args)` → `classe.m(obj, args)` (avec kwargs possibles).
pub fn call_method_named(
    ctx: &Ctx,
    env: &Env,
    obj_idx: u32,
    name: &str,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    let (class, _) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
    let f = class_member(ctx, class, name).ok_or_else(|| {
        EvalError::new(format!("méthode '{name}' inconnue"), line)
    })?;
    let mut all = Vec::with_capacity(args.len() + 1);
    all.push(Value::Object(obj_idx));
    all.extend(args);
    call_fn_named(ctx, env, f, all, named, line)
}

/// `obj.x = v` — écrit dans les champs de l'instance.
pub fn set_field(
    ctx: &Ctx,
    obj_idx: u32,
    name: &str,
    v: Value,
    line: u32,
) -> Result<(), EvalError> {
    let (_, fields) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
    fields.set(name, v);
    Ok(())
}
