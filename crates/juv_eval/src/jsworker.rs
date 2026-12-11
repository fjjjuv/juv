//! Persistent Node.js bridge (M7) — `node` worker (engine in
//! `worker.rs`); `f` pointed through after `require(m)`; `enc`
//! keeps `undefined`/fn/bigint/circular in `O` (remote objects);
//! `o.apply` preserves `this` for methods (`"h"` present).

use crate::error::EvalError;
use crate::json::json_str;
use crate::json_parse::Json;
use crate::value::Value;
use crate::worker::{args_json, kw_json, roundtrip, Worker};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

static W: OnceLock<Mutex<Option<Worker>>> = OnceLock::new();
static JS_EXE: OnceLock<String> = OnceLock::new();

fn js_exe() -> Option<String> {
    match JS_EXE.get_or_init(|| {
        if Command::new("node").arg("--version").output().is_ok() {
            "node".to_string()
        } else {
            String::new()
        }
    }) {
        s if s.is_empty() => None,
        s => Some(s.clone()),
    }
}

const JSSCRIPT: &str = r#"const rl=require('readline').createInterface({input:process.stdin});
const O=[];const W={};
function enc(v){
const t=typeof v;
const plain=v===null||t!=='object'&&t!=='function'||Array.isArray(v)||(v.constructor===Object);
if(t==='bigint'||t==='symbol'||t==='undefined'||t==='function'||!plain){O.push(v);return{ok:true,h:O.length-1}}
try{JSON.stringify(v);return{ok:true,r:v}}catch(e){O.push(v);return{ok:true,h:O.length-1}}}
rl.on('line',l=>{try{const r=JSON.parse(l);const h=('h' in r);
if('w' in r){if(!W[r.w])W[r.w]=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync(r.w))).exports;
console.log(JSON.stringify(enc(W[r.w][r.f](...r.a))));return}
let o=h?O[r.h]:require(r.m);
if('g' in r){let v=o;for(const p of r.g.split('.'))v=v[p];
console.log(JSON.stringify(enc(v)));return}
if(h&&r.f==='__getitem__'){console.log(JSON.stringify(enc(o[r.a[0]])));return}
if(h&&r.f==='__setitem__'){o[r.a[0]]=r.a[1];console.log('{"ok":true,"r":null}');return}
for(const p of r.f.split('.'))o=o[p];
if(r.k)r.a.push(r.k);
const res=h?o.apply(O[r.h],r.a):o(...r.a);
console.log(JSON.stringify(enc(res)))}
catch(e){console.log(JSON.stringify({ok:false,e:e.name+': '+e.message}))}});"#;

fn spawn() -> Result<Worker, EvalError> {
    let exe = js_exe()
        .ok_or_else(|| EvalError::new(juv_rt::terr!("foreign node: `node` runtime not found", "foreign node : runtime `node` introuvable"), 0))?;
    Worker::spawn({
        let mut c = Command::new(exe);
        c.args(["-e", JSSCRIPT]);
        c
    })
}

/// `require(m).f(args)` → raw `Json` (shape decided by `-> ty`).
pub fn call(m: &str, f: &str, a: &[Value], line: u32) -> Result<Json, EvalError> {
    let r = format!(
        "{{\"m\":{},\"f\":{},\"a\":{}}}",
        json_str(m),
        json_str(f),
        args_json(a, f, line)?
    );
    roundtrip(&W, spawn, &r, f, "js", "node", line)
}

/// T2 — export wasm `path.f(args)` → `Json` brut. Args = nombres
/// JSON (i64 > 2^53 loses precision — v0 bridge limit).
/// `wstr`: `-> str` = i32 pointer to NUL-terminated string in
/// the instance's memory — **house host only** (Node has no
/// memory access: failure → direct error).
/// House host `wasm::call` first (zero deps); the Node
/// worker stays as fallback (imports, out-of-subset opcodes).
pub fn call_wasm(
    path: &str,
    f: &str,
    a: &[Value],
    wstr: bool,
    line: u32,
) -> Result<Json, EvalError> {
    match crate::wasm::call(path, f, a, wstr) {
        Ok(j) => return Ok(j),
        Err(e) => {
            if wstr || js_exe().is_none() {
                return Err(EvalError::new(
                    juv_rt::terr!("{} (node not found)", "{} (node introuvable)", e.msg),
                    line,
                ));
            }
        }
    }
    let r = format!(
        "{{\"w\":{},\"f\":{},\"a\":{}}}",
        json_str(path),
        json_str(f),
        args_json(a, f, line)?
    );
    roundtrip(&W, spawn, &r, f, "js", "wasm", line)
}

/// `O[id].name` → raw `Json` (property, dotted paths OK).
pub fn get_prop(id: i64, name: &str, line: u32) -> Result<Json, EvalError> {
    let r = format!("{{\"h\":{id},\"g\":{}}}", json_str(name));
    roundtrip(&W, spawn, &r, name, "js", "node", line)
}

/// `O[id].name(args)` → raw `Json`; kwargs → last arg object.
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
    roundtrip(&W, spawn, &r, name, "js", "node", line)
}
