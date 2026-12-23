//! `shm_*` builtins — named shared-memory segments (T1).

use super::*;

/// `Ok(Some(v))` if `name` is a shm builtin; `Ok(None)` → not ours.
pub(crate) fn call(name: &str, args: &[Value], line: u32) -> Result<Option<Value>, EvalError> {
            if matches!(name, "shm_init" | "shm_put" | "shm_get"
                | "shm_getlist" | "shm_close" | "shm_refs" | "shm_free"
                | "shm_put_t" | "shm_get_t" | "shm_sweep"
                | "shm_tptr" | "shm_tinfo")
            {
                let Some(Value::Str(n)) = args.first() else {
                    return Err(EvalError::new(
                        juv_rt::terr!("{name}(\"name\", ..) expected", "{name}(\"nom\", ..) attendu"),
                        line,
                    ));
                };
                let i = match args.get(1) {
                    Some(Value::Int(i)) => *i,
                    _ => 0,
                };
                return (match name {
                    "shm_init" => crate::shm::init(n, i, line),
                    "shm_put" => match args.get(2) {
                        Some(Value::Int(v)) => {
                            crate::shmblk::put(n, i, *v, line)
                        }
                        Some(Value::List(xs)) => {
                            let xs = xs.lock().unwrap().clone();
                            crate::shmblk::put_blk(n, i, &xs, line)
                        }
                        _ => Err(EvalError::new(
                            juv_rt::terr!("shm_put(name, i, int|list<int>) expected", "shm_put(nom, i, int|list<int>) attendu"),
                            line,
                        )),
                    },
                    "shm_getlist" => crate::shmblk::get_blk(n, i, line),
                    "shm_put_t" => match args.get(2) {
                        Some(v) => crate::shmt::put_t(n, i, v, line),
                        _ => Err(EvalError::new(
                            juv_rt::terr!("shm_put_t(name, off, tensor) expected", "shm_put_t(nom, off, tenseur) attendu"),
                            line,
                        )),
                    },
                    "shm_get_t" => crate::shmt2::get_t(n, i, line),
                    "shm_tptr" => crate::shmzt::tptr(n, i, line),
                    "shm_tinfo" => crate::shmzt::tinfo(n, i, line),
                    "shm_sweep" => crate::shmt::sweep(n, line),
                    "shm_close" => crate::shmblk::close(n, line),
                    "shm_refs" => crate::shmblk::refs(n, line),
                    "shm_free" => crate::shmblk::free(n, line),
                    _ => crate::shmblk::get(n, i, line),
                }).map(Some);
            }
    Ok(None)
}
