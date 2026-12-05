//! Buffers TMAD v0 (M5) — format binaire auto-descriptif pour
//! l'échange de données numériques avec C/Python sans sérialisation
//! coûteuse : un en-tête fixe + dims + données contiguës.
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
        _ => Err(format!("{name} attend une list, pas {}", v.type_name())),
    }
}

/// list[int] | list[float] → octets TMAD1 (1 dim). Homogène requis.
fn encode(items: &[RtValue]) -> Result<Vec<u8>, String> {
    let dt = match items.first() {
        None => DT_INT,
        Some(RtValue::Int(_)) => DT_INT,
        Some(RtValue::Float(_)) => DT_FLOAT,
        Some(v) => {
            return Err(format!(
                "buf_write : élément {} non numérique",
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
                    "buf_write : list hétérogène (int et float mélangés)".into(),
                )
            }
        }
    }
    Ok(b)
}

/// Octets → (dtype, dims). Tolère la troncation → Err propre.
fn header(b: &[u8]) -> Result<(u8, Vec<u64>), String> {
    if b.len() < 8 || &b[..5] != MAGIC {
        return Err("pas un buffer TMAD1".into());
    }
    let (dt, nd) = (b[5], b[6] as usize);
    if dt != DT_INT && dt != DT_FLOAT {
        return Err(format!("dtype TMAD inconnu: {dt}"));
    }
    if nd == 0 || nd > MAX_DIMS || b.len() < 8 + nd * 8 {
        return Err(format!("ndims TMAD invalide: {nd}"));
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
        return Err("buffer TMAD tronqué".into());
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
        _ => Err(format!("{name} attend (str, ...)")),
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
            _ => Err("buf_write attend (str, list)".into()),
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
        _ => Err(format!("buf inconnu: {name}")),
    }
}
