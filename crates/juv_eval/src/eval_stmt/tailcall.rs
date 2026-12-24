//! Tail-call detection + signature naming.

use super::*;

/// `return f(args)` where `f` is a NAMED fn (C6 cont. — TCO
/// mutuelle) → `TailCall` : `call_func_in` reboucle SUR LA CIBLE
/// instead of pushing — f↔g at constant stack. Targets: `Func(i)`
/// (fn de module) ou `Closure` BoundFn (env capturé emporté) ;
/// args positionnels uniquement (Spread/Kwarg → éval normale).
pub(crate) fn try_tailcall(
    ctx: &Ctx,
    env: &Env,
    func: NodeId,
    args: &[NodeId],
) -> Result<Option<Flow>, EvalError> {
    let NodeKind::Ident(n) = ctx.g.kind(func) else {
        return Ok(None);
    };
    let mut tc = match env.get(n) {
        Some(Value::Func(i)) => crate::error::TC {
            i,
            home: None,
            skey: i as u64,
            args: Vec::new(),
        },
        Some(Value::Closure(ci)) => match ctx.rt.closure_get(ci) {
            Some((_, crate::closures::ClosureBody::BoundFn(j), cap)) => {
                crate::error::TC {
                    i: j,
                    home: Some(cap),
                    skey: j as u64 | ((ci as u64 + 1) << 32),
                    args: Vec::new(),
                }
            }
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    for a in args {
        match ctx.g.kind(*a) {
            NodeKind::Spread(_) | NodeKind::Kwarg { .. } | NodeKind::KwSpread(_) => {
                return Ok(None)
            }
            _ => tc.args.push(eval_expr(ctx, env, *a)?),
        }
    }
    Ok(Some(Flow::TailCall(Box::new(tc))))
}

/// Signature name for tracing: homogeneous list → `list<int>` /
/// `list<float>` / `list<bool>` / `list<str>`, else `"list"`;
/// homogeneous set → `set<int>`/`set<str>`; dict with homogeneous
/// keys and values → `dict<int|str,int|float>`; else `"set"`/`"dict"`.
pub(crate) fn sig_name(v: &Value) -> &'static str {
    if let Value::Set(s) = v {
        let it = s.lock().unwrap();
        let Some(first) = it.iter().next() else { return "set" };
        let k = first.to_value().type_name();
        return match k {
            "int" if it.iter().all(|x| matches!(x, juv_rt::RtKey::Int(_))) => {
                "set<int>"
            }
            "str" if it.iter().all(|x| matches!(x, juv_rt::RtKey::Str(_))) => {
                "set<str>"
            }
            _ => "set",
        };
    }
    if let Value::Dict(d) = v {
        let it = d.lock().unwrap();
        // Dict whose str keys = a `foreign struct` layout
        // déclaré → signature `struct:Nom` (ABI pointeur).
        if !it.is_empty()
            && it.keys()
                .all(|k| matches!(k, juv_rt::RtKey::Str(_)))
        {
            let keys: std::collections::BTreeSet<&str> = it
                .keys()
                .map(|k| match k {
                    juv_rt::RtKey::Str(s) => s.as_str(),
                    _ => "",
                })
                .collect();
            if let Some((sn, _)) = juv_cgen::struct_for_keys(&keys) {
                return Box::leak(
                    format!("struct:{sn}").into_boxed_str(),
                );
            }
        }
        let Some((k0, v0)) = it.iter().next() else { return "dict" };
        let (kn, vn) = (k0.to_value().type_name(), v0.type_name());
        if !it.iter().all(|(k, x)| {
            k.to_value().type_name() == kn && x.type_name() == vn
        }) {
            return "dict";
        }
        return match (kn, vn) {
            ("int", "int") => "dict<int,int>",
            ("int", "float") => "dict<int,float>",
            ("int", "str") => "dict<int,str>",
            ("int", "bool") => "dict<int,bool>",
            ("str", "int") => "dict<str,int>",
            ("str", "float") => "dict<str,float>",
            ("str", "str") => "dict<str,str>",
            ("str", "bool") => "dict<str,bool>",
            _ => "dict",
        };
    }
    let Value::List(l) = v else {
        return v.type_name();
    };
    let it = l.lock().unwrap();
    if it.is_empty() {
        return "list";
    }
    let first = it[0].type_name();
    if it.iter().all(|x| x.type_name() == first) {
        match first {
            "int" => "list<int>",
            "float" => "list<float>",
            "bool" => "list<bool>",
            "str" => "list<str>",
            _ => "list",
        }
    } else {
        "list"
    }
}

