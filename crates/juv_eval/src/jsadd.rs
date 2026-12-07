//! `jadd(l, r)` — `+` JS pour l'ingest : si un opérande est
//! Str/List/Dict → concaténation texte JS (`"j"+1`→"j1",
//! `[1,2]+3`→"1,23", dict→`[object Object]`) ; sinon `+` natif
//! après coercition numérique (`none`→0, `bool`→int — `null+1`=1,
//! `true+1`=2). `/`/`*`/`-` restent les op natifs Juv.

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use juv_syntax::BinOp;

/// `jadd(l, r)` — concat JS ou `+` numérique coercé.
pub fn js_add(args: &[Value], line: u32) -> Result<Value, EvalError> {
    let [l, r] = args else {
        return Err(EvalError::new("jadd attend 2 args", line));
    };
    let txt = |v: &Value| {
        matches!(v, Value::Str(_) | Value::List(_) | Value::Dict(_))
    };
    if txt(l) || txt(r) {
        return Ok(Value::Str(format!("{}{}", jtxt(l), jtxt(r))));
    }
    let num = |v: &Value| match v {
        Value::None => Value::Int(0),
        Value::Bool(b) => Value::Int(*b as i64),
        v => v.clone(),
    };
    apply_binop(BinOp::Add, num(l), num(r), line)
}

/// `String(v)` JS pour `+` : str brut, float intégral→int,
/// `none`→`"null"`, liste jointe `,`, dict/objet→`[object Object]`.
fn jtxt(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) if f.fract() == 0.0 && f.is_finite() && f.abs() < 9e15 => {
            format!("{}", *f as i64)
        }
        Value::Float(f) => format!("{f}"),
        Value::Bool(b) => b.to_string(),
        Value::None => "null".into(),
        Value::List(l) => l
            .lock()
            .unwrap()
            .iter()
            .map(jtxt)
            .collect::<Vec<_>>()
            .join(","),
        _ => "[object Object]".into(),
    }
}

/// `jtypeof("nom")` : `typeof x` JS sur nom possiblement non lié —
/// JS ne jette jamais → `"undefined"` (évalué paresseusement, le
/// `Name` n'est pas résolu par l'appelant).
pub fn js_typeof(env: &Env, args: &[Value], line: u32)
    -> Result<Value, EvalError> {
    let Some(Value::Str(n)) = args.first() else {
        return Err(EvalError::new("jtypeof attend (\"nom\")", line));
    };
    match env.get(n) {
        Some(v) => juv_rt::call_builtin("jstype", &[v])
            .map_err(|m| EvalError::new(m, line)),
        None => Ok(Value::Str("undefined".into())),
    }
}
