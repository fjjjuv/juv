//! `wasm_*` builtins — exposed wasm memory of the cached instance (T2).

use super::*;

/// `Ok(Some(v))` if `name` is a wasm-mem builtin; `Ok(None)` → not ours.
pub(crate) fn call(name: &str, args: &[Value], line: u32) -> Result<Option<Value>, EvalError> {
            if matches!(name, "wasm_read" | "wasm_write"
                | "wasm_setg" | "wasm_imp")
            {
                let Some(Value::Str(p)) = args.first() else {
                    return Err(EvalError::new(
                        juv_rt::terr!("{name}(\"f.wasm\", off, ..) expected", "{name}(\"f.wasm\", off, ..) attendu"),
                        line,
                    ));
                };
                let off = match args.get(1) {
                    Some(Value::Int(i)) => *i,
                    _ => 0,
                };
                return (match (name, args.get(2)) {
                    ("wasm_read", Some(Value::Int(l))) => {
                        crate::wasm::mem_read(p, off, *l, line)
                    }
                    ("wasm_write", Some(Value::Str(s))) => {
                        crate::wasm::mem_write(p, off, s, line)
                    }
                    ("wasm_setg", Some(v)) => {
                        let Some(Value::Str(n)) = args.get(1) else {
                            return Err(EvalError::new(
                                juv_rt::terr!("wasm_setg(\"f.wasm\", \"name\", v) expected", "wasm_setg(\"f.wasm\", \"nom\", v) attendu"),
                                line,
                            ));
                        };
                        crate::wasm::set_global(p, n, v, line)
                    }
                    ("wasm_imp", Some(f)) => {
                        let Some(Value::Str(n)) = args.get(1) else {
                            return Err(EvalError::new(
                                juv_rt::terr!("wasm_imp(\"f.wasm\", \"name\", f) expected", "wasm_imp(\"f.wasm\", \"nom\", f) attendu"),
                                line,
                            ));
                        };
                        crate::wasm::set_imp(p, n, f, line)
                    }
                    _ => Err(EvalError::new(
                        juv_rt::terr!("{name}(\"f.wasm\", off, len|str) expected", "{name}(\"f.wasm\", off, len|str) attendu"),
                        line,
                    )),
                }).map(Some);
            }
    Ok(None)
}
