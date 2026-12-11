//! Set builtins: `set` constructor, mutations and algebra.

use crate::{RtKey, RtValue};
use std::collections::BTreeSet;

pub const SET_FNS: &[&str] =
    &["set", "add", "discard", "union", "inter", "diff"];

fn set_of(name: &str, v: &RtValue) -> Result<crate::JuvSet, String> {
    match v {
        RtValue::Set(s) => Ok(s.clone()),
        other => Err(crate::terr!("{name} expects set, not {}", "{name} attend set, pas {}", other.type_name())),
    }
}

/// Iterable elements → keys (list, dict→keys, set, str→chars).
fn keys_of(name: &str, v: &RtValue) -> Result<BTreeSet<RtKey>, String> {
    match v {
        RtValue::Set(s) => Ok(s.lock().unwrap().clone()),
        RtValue::List(l) => l
            .lock()
            .unwrap()
            .iter()
            .map(RtKey::of)
            .collect::<Result<_, _>>(),
        RtValue::Dict(d) => Ok(d.lock().unwrap().keys().cloned().collect()),
        RtValue::Str(s) => Ok(s
            .chars()
            .map(|c| RtKey::Str(c.to_string()))
            .collect()),
        other => {
            Err(crate::terr!("{name} not iterable ({})", "{name} non-itérable ({})", other.type_name()))
        }
    }
}

pub fn call_set(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        // `set()` → empty; `set(l|d|s)` → conversion
        "set" => match args {
            [] => Ok(RtValue::set(BTreeSet::new())),
            [v] => keys_of(name, v).map(RtValue::set),
            _ => Err(crate::terr!("set expects 0-1 arg, got {}", "set attend 0-1 arg, reçu {}", args.len())),
        },
        "add" => match args {
            [s, v] => {
                let g = set_of(name, s)?;
                let k = RtKey::of(v)?;
                g.lock().unwrap().insert(k);
                Ok(RtValue::None)
            }
            _ => Err(crate::terr!("add expects 2 args, got {}", "add attend 2 args, reçu {}", args.len())),
        },
        "discard" => match args {
            [s, v] => {
                let g = set_of(name, s)?;
                let k = RtKey::of(v)?;
                g.lock().unwrap().remove(&k);
                Ok(RtValue::None)
            }
            _ => Err(crate::terr!("discard expects 2 args, got {}", "discard attend 2 args, reçu {}", args.len())),
        },
        "union" | "inter" | "diff" => match args {
            [a, b] => {
                let sa = keys_of(name, a)?;
                let sb = keys_of(name, b)?;
                let out: BTreeSet<RtKey> = match name {
                    "union" => sa.union(&sb).cloned().collect(),
                    "inter" => sa.intersection(&sb).cloned().collect(),
                    _ => sa.difference(&sb).cloned().collect(),
                };
                Ok(RtValue::set(out))
            }
            _ => Err(crate::terr!("{name} expects 2 args, got {}", "{name} attend 2 args, reçu {}", args.len())),
        },
        _ => Err(crate::terr!("unknown set: {name}", "set inconnu: {name}")),
    }
}
