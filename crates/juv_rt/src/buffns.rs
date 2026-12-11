//! TMAD buffers v0 (M5) — self-describing binary format for
//! exchanging numeric data with C/Python without costly
//! serialization: fixed header + dims + contiguous data.
//!
//! Layout (voir docs/tmad/SPEC.md) :
//!   "TMAD1" | dtype u8 (1=i64, 2=f64) | ndims u8 | rsvd u8 |
//!   dims ndims×u64le | données n×8o little-endian, n = ∏dims.

use crate::RtValue;

pub const BUF_FNS: &[&str] = &["buf_write", "buf_read", "buf_info"];

const MAGIC: &[u8; 5] = b"TMAD1";
const DT_INT: u8 = 1;
const DT_FLOAT: u8 = 2;
const MAX_DIMS: usize = 8;

fn as_list(name: &str, v: &RtValue) -> Result<Vec<RtValue>, String> {
    match v {
        RtValue::List(l) => Ok(l.lock().unwrap().clone()),
        _ => Err(crate::terr!("{name} expects a list, not {}", "{name} attend une list, pas {}", v.type_name())),
    }
}

/// list[int] | list[float] → TMAD1 bytes (1 dim). Homogeneous required.
fn encode(items: &[RtValue]) -> Result<Vec<u8>, String> {
    let dt = match items.first() {
        None => DT_INT,
        Some(RtValue::Int(_)) => DT_INT,
        Some(RtValue::Float(_)) => DT_FLOAT,
        Some(v) => {
            return Err(crate::terr!(
                "buf_write: non-numeric element {}", "buf_write : élément {} non numérique",
                v.type_name()
            ))
        }
    };
    let n = items.len();
    let mut b = Vec::with_capacity(16 + n * 8);
    b.extend_from_slice(MAGIC);
    b.extend_from_slice(&[dt, 1, 0]);
    b.extend_from_slice(&(n as u64).to_le_bytes());
    for it in items {
        match (dt, it) {
            (DT_INT, RtValue::Int(i)) => b.extend_from_slice(&i.to_le_bytes()),
            (DT_FLOAT, RtValue::Float(f)) => {
                b.extend_from_slice(&f.to_le_bytes())
            }
            _ => {
                return Err(
                    crate::terr!("buf_write: heterogeneous list (int and float mixed)", "buf_write : list hétérogène (int et float mélangés)"),
                )
            }
        }
    }
    Ok(b)
}

/// Bytes → (dtype, dims). Tolerates truncation → clean Err.
fn header(b: &[u8]) -> Result<(u8, Vec<u64>), String> {
    if b.len() < 8 || &b[..5] != MAGIC {
        return Err(crate::terr!("not a TMAD1 buffer", "pas un buffer TMAD1"));
    }
    let (dt, nd) = (b[5], b[6] as usize);
    if dt != DT_INT && dt != DT_FLOAT {
        return Err(crate::terr!("unknown TMAD dtype: {dt}", "dtype TMAD inconnu: {dt}"));
    }
    if nd == 0 || nd > MAX_DIMS || b.len() < 8 + nd * 8 {
        return Err(crate::terr!("invalid TMAD ndims: {nd}", "ndims TMAD invalide: {nd}"));
    }
    let mut dims = Vec::with_capacity(nd);
    for i in 0..nd {
        let o = 8 + i * 8;
        dims.push(u64::from_le_bytes(b[o..o + 8].try_into().unwrap()));
    }
    Ok((dt, dims))
}

fn decode(b: &[u8]) -> Result<Vec<RtValue>, String> {
    let (dt, dims) = header(b)?;
    let n: u64 = dims.iter().product();
    let data = 8 + dims.len() * 8;
    if n > (b.len() - data) as u64 / 8 {
        return Err(crate::terr!("truncated TMAD buffer", "buffer TMAD tronqué"));
    }
    let mut out = Vec::with_capacity(n as usize);
    for i in 0..n as usize {
        let o = data + i * 8;
        let raw: [u8; 8] = b[o..o + 8].try_into().unwrap();
        out.push(if dt == DT_INT {
            RtValue::Int(i64::from_le_bytes(raw))
        } else {
            RtValue::Float(f64::from_le_bytes(raw))
        });
    }
    Ok(out)
}

fn one_path(name: &str, args: &[RtValue]) -> Result<String, String> {
    match args {
        [RtValue::Str(p)] => Ok(p.clone()),
        _ => Err(crate::terr!("{name} expects (str, ...)", "{name} attend (str, ...)")),
    }
}

pub fn call_buf(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "buf_write" => match args {
            [RtValue::Str(p), v] => {
                let items = as_list(name, v)?;
                std::fs::write(p, encode(&items)?)
                    .map(|_| RtValue::None)
                    .map_err(|e| format!("buf_write({p}): {e}"))
            }
            _ => Err(crate::terr!("buf_write expects (str, list)", "buf_write attend (str, list)")),
        },
        "buf_read" => {
            let p = one_path(name, args)?;
            let b = std::fs::read(&p)
                .map_err(|e| format!("buf_read({p}): {e}"))?;
            Ok(RtValue::list(decode(&b)?))
        }
        "buf_info" => {
            let p = one_path(name, args)?;
            let b = std::fs::read(&p)
                .map_err(|e| format!("buf_info({p}): {e}"))?;
            let (dt, dims) = header(&b)?;
            let t = if dt == DT_INT { "i64" } else { "f64" };
            let ds: Vec<String> =
                dims.iter().map(|d| d.to_string()).collect();
            Ok(RtValue::Str(format!("TMAD1 {t}[{}]", ds.join("x"))))
        }
        _ => Err(crate::terr!("unknown buf: {name}", "buf inconnu: {name}")),
    }
}
