//! Persistent Python bridge (M7) — `python -u` worker (engine in
//! `worker.rs`); `f` pointed through after `__import__`; `enc`
//! keeps any non-serializable result in `OBJS` (remote objects).
//! Bonus: Python state survives between Juv calls.

use crate::error::EvalError;
use crate::json::json_str;
use crate::json_parse::Json;
use crate::value::Value;
use crate::worker::{args_json, kw_json, roundtrip, Worker};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

static W: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
static PY_EXE: OnceLock<String> = OnceLock::new();

/// `python` then `python3` — `""` = absent.
fn py_exe() -> Option<String> {
    match PY_EXE.get_or_init(|| {
        ["python", "python3"]
            .iter()
            .find(|e| Command::new(e).arg("--version").output().is_ok())
            .map(|e| e.to_string())
            .unwrap_or_default()
    }) {
        s if s.is_empty() => None,
        s => Some(s.clone()),
    }
}

const PYSCRIPT: &str = r#"import sys,json,mmap,struct,types
# juvshm — same named segment as the Juv shm (mmap tagname =
# CreateFileMappingW; POSIX: /dev/shm/<name>) → real zero-copy
# across languages between the Python worker and the Juv process.
_S={}
def _op(n):
    if n in _S:return _S[n]
    if sys.platform=="win32":
        h=mmap.mmap(-1,64,tagname=n)
        c=struct.unpack_from("<Q",h,8)[0];h.close()
        m=mmap.mmap(-1,64+8*c,tagname=n)
    else:
        import os;fd=os.open("/dev/shm/"+n,os.O_RDWR)
        c=struct.unpack_from("<Q",os.pread(fd,8,8))[0]
        m=mmap.mmap(fd,64+8*c);os.close(fd)
    if struct.unpack_from("<I",m,0)[0]!=0x4D48534A:
        raise RuntimeError("invalid segment '"+n+"'")
    _S[n]=(m,c);return m,c
def shm_get(n,i):
    m,c=_op(n)
    if i<0 or i>=c:raise IndexError("shm_get out of bounds")
    return struct.unpack_from("<q",m,64+8*i)[0]
def shm_put(n,i,v):
    m,c=_op(n)
    if i<0 or i>=c:raise IndexError("shm_put out of bounds")
    struct.pack_into("<q",m,64+8*i,int(v))
_j=types.ModuleType("juvshm");_j.shm_get=shm_get;_j.shm_put=shm_put
sys.modules["juvshm"]=_j
OBJS=[]
JSONT=(int,float,str,bool,list,tuple,dict,type(None))
def enc(v):
    if type(v) not in JSONT:
        OBJS.append(v)
        return {"ok":True,"h":len(OBJS)-1}
    try:
        json.dumps(v)
        return {"ok":True,"r":v}
    except Exception:
        OBJS.append(v)
        return {"ok":True,"h":len(OBJS)-1}
for line in sys.stdin:
    try:
        r=json.loads(line)
        o=OBJS[r["h"]] if "h" in r else __import__(r["m"],fromlist=[r["f"].split(".")[0]])
        if "g" in r:
            v=o
            for p in r["g"].split("."):
                v=getattr(v,p)
            print(json.dumps(enc(v)),flush=True)
            continue
        for p in r["f"].split("."):
            o=getattr(o,p)
        print(json.dumps(enc(o(*r["a"],**r.get("k",{})))),flush=True)
    except Exception as e:
        print(json.dumps({"ok":False,"e":type(e).__name__+": "+str(e)}),flush=True)"#;

fn spawn() -> Result<Worker, EvalError> {
    let exe = py_exe().ok_or_else(|| {
        EvalError::new(
            juv_rt::terr!("foreign python: `python`/`python3` interpreter not found", "foreign python : interpréteur `python`/`python3` introuvable"),
            0,
        )
    })?;
    Worker::spawn({
        let mut c = Command::new(exe);
        c.args(["-u", "-c", PYSCRIPT]);
        c
    })
}

/// `mod.fn(args)` → raw `Json` (shape decided by `-> ty`).
pub fn call(m: &str, f: &str, a: &[Value], line: u32) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"m\":{},\"f\":{},\"a\":{}}}",
        json_str(m),
        json_str(f),
        args_json(a, f, line)?
    );
    roundtrip(&W, spawn, &r, f, "py", "python", line)
}

/// `OBJS[id].name` → `Json` brut (propriété, chemins pointés OK).
pub fn get_prop(id: i64, name: &str, line: u32) -> Result<Json, EvalError> {
    let r = format!("{{\"h\":{id},\"g\":{}}}", json_str(name));
    roundtrip(&W, spawn, &r, name, "py", "python", line)
}

/// `OBJS[id].name(args, **kwargs)` → `Json` brut.
pub fn call_method(
    id: i64,
    name: &str,
    a: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"h\":{id},\"f\":{},\"a\":{}{}}}",
        json_str(name),
        args_json(a, name, line)?,
        kw_json(named, name, line)?
    );
    roundtrip(&W, spawn, &r, name, "py", "python", line)
}
