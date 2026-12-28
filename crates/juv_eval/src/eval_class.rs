//! POO minimale : `class C:` → `Value::Class` ; `C(args)` →
//! `Value::Object` (`init` constructor); `obj.m()` → method with
//! `self` injecté ; `obj.x` / `obj.x = v` → champs.
//!
//! Une classe = un env (méthodes + attributs de classe). Une instance =
//! (class, field env). `self` is a parameter like any other —
//! convention, not magic.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::{eval_expr, Ctx};
use crate::eval_stmt::{call_fn_named, fn_index_of, run_stmt};
use crate::rt::{ClassDef, ObjectInst};
use crate::value::Value;
use juv_gsp::NodeId;

pub use crate::member::{
    call_method_named, class_member, obj_member, set_field,
};

/// `class C [(Base)]: <body>` — runs the body in a dedicated
/// env (methods + class attributes), registers the class, binds its name.
pub fn eval_class(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    base: &Option<NodeId>,
    body: &[NodeId],
    line: u32,
) -> Result<(), EvalError> {
    // `class B(A)` — the base must evaluate to a class
    let base_idx = match base {
        Some(b) => match eval_expr(ctx, env, *b)? {
            Value::Class(i) => Some(i),
            other => {
                return Err(EvalError::new(
                    juv_rt::terr!("non-class base: {}", "base non-classe : {}", other.type_name()),
                    line,
                ))
            }
        },
        None => None,
    };
    // Class env = child of the enclosing env: methods see
    // the defining module/scope (`Counter.total` in `inc`).
    let cenv = env.child_scope();
    // NO builtins in the class frame: `get_local` is used
    // by class_member — a local builtin would be mistaken for a member
    // (`str` dunder → récursion infinie). Les builtins restent
    // visible in method bodies via the parent chain.
    // Method pre-binding (like a module: resolve → Func + home)
    for &s in body {
        if let juv_gsp::NodeKind::FnDef { name: m, .. } = ctx.g.kind(s) {
            // Résolution PAR NŒUD : plusieurs classes/modules peuvent
            // define `init` — the name→fn map isn't enough.
            if let Some(i) = fn_index_of(ctx, s) {
                let v = Value::Func(i);
                cenv.set(m, v);
                // Home = scope ENGLOBANT, pas cenv : sinon `len`
                // inside `def len` resolves to the method itself
                // (récursion). Membres : via `self`/`C.attr`.
                ctx.rt.set_home(i, env);
            }
        }
    }
    // Body: plain `x = v` = local CLASS attribute (`cenv.set`),
    // never the global assign — a builtin name (`count`, `len`…)
    // would otherwise leak to the root env via `env.assign`.
    for &s in body {
        if let juv_gsp::NodeKind::Assign { name: m, value, .. } =
            ctx.g.kind(s)
        {
            let v = eval_expr(ctx, &cenv, *value)?;
            cenv.set(m, v);
        } else {
            run_stmt(ctx, &cenv, s)?;
            // `def` exécuté dans cenv → BoundFn a capturé cenv ;
            // on re-lie à l'env englobant (même raison que
            // `set_home` ci-dessus). Un décorateur peut avoir
            // remplacé la valeur — on ne touche qu'au BoundFn.
            if let juv_gsp::NodeKind::FnDef { name: m, .. } = ctx.g.kind(s) {
                if let Some(Value::Closure(ci)) = cenv.get_local(m) {
                    if let Some((crate::closures::ClosureBody::BoundFn(i), _)) =
                        ctx.rt.closure_body(ci)
                    {
                        ctx.rt.closure_set_env(ci, env);
                        ctx.rt.set_home(i, env);
                    }
                }
            }
        }
    }
    let idx = ctx.rt.push_class(ClassDef {
        name: name.to_string(),
        env: cenv,
        base: base_idx,
    });
    // `fn → classe définissante` : curseur `super()` — la classe
    // de DÉFINITION, pas `type(self)` (sinon `super().init()`
    // boucle quand une sous-classe hérite de la méthode).
    // Les `@staticmethod` sont exclues : pas de `self` → pas de
    // curseur (parité Python, pas de `__class__` cell).
    for &s in body {
        if let Some(i) = fn_index_of(ctx, s) {
            if !ctx.rt.is_static(i) {
                ctx.rt.set_fn_class(i, idx);
            }
        }
    }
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
            juv_rt::terr!("'{n}' without init takes no arguments", "'{n}' sans init n'attend pas d'arguments"),
            line,
        ));
    }
    Ok(obj)
}

