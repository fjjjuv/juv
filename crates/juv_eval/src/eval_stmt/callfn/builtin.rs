//! `Value::Builtin` call dispatch — FFI/HOF/shm/wasm intercepts
//! then runtime-state builtins, then the generic table.

use super::*;

pub(crate) fn call(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
            // FFI `foreign`: dynamic marshalling → native call.
            if let Some(r) = crate::ffcall::call_foreign(name, &args, line, ctx, env) {
                return r;
            }
            // HOF (map/filter/reduce/sorted+key) : ils rappellent du
            // Juv code → needs ctx, intercepted here.
            if let Some(v) = crate::hofs::call_hof(name, &args, ctx, env, line)? {
                return Ok(v);
            }
            // I-4 PPS — `capable("sort", n, [specs])`: binds the
            // 1st available impl (c/python/node/wasm/ruby/php).
            if name == "capable" {
                let (Some(Value::Str(cap)), Some(Value::Int(n)), Some(Value::List(sp))) =
                    (args.first(), args.get(1), args.get(2))
                else {
                    return Err(EvalError::new(
                        juv_rt::terr!("capable(cap, arity, [specs]) expected", "capable(cap, arité, [specs]) attendu"),
                        line,
                    ));
                };
                let specs = sp.lock().unwrap().clone();
                return crate::caps::capable(env, cap, *n as usize, &specs, line);
            }
            // T1 — mémoire partagée nommée zéro-copie (segments
            // `shm_init/put/get` — visible across processes).
            if let Some(v) = shm::call(name, &args, line)? {
                return Ok(v);
            }
            // T2 — exposed wasm memory: `wasm_read/write` on
            // the cached instance (memory shared with calls).
            if let Some(v) = wasmcall::call(name, &args, line)? {
                return Ok(v);
            }
            // I-6 suite — `refondre("f")` : décristallise `f` —
            // removes the signature from the crystal AND unbinds native.
            if name == "refondre" {
                let Some(Value::Str(n)) = args.first() else {
                    return Err(EvalError::new(
                        juv_rt::terr!("refondre(\"name\") expected", "refondre(\"nom\") attendu"),
                        line,
                    ));
                };
                let was = crate::traces::refondre(n);
                juv_cgen::unregister(n);
                return Ok(Value::Bool(was));
            }
            // `o.k`/`o.k=v` JS (ingest): dict/object/list agnostic,
            // getters/setters `get_k`/`set_k` compris.
            if matches!(name, "jget" | "jdel" | "jset" | "jadd" | "jtypeof") {
                return crate::jsprop::js_prop(ctx, env, name, &args, line);
            }
            // Builtins dépendant de l'état runtime (classes/objets)
    stateb::call(ctx, env, name, args, line)
}
