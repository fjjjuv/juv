//! Fonctions hôtes (T2) — table `mod.name` pour les imports Wasm.
//! WASI-lite : `fd_write` (stdout/stderr depuis la mémoire
//! linéaire), `proc_exit` (arrêt propre). Signature validée par
//! l'arité du type importé.

use super::bin::V;
use super::run::Inst;
use std::io::Write;

/// `fd_write(fd, iovs, niovs, nwr)` — WASI preview1 : écrit les
/// iovecs `[ptr,len]…` vers fd 1/2, nombre écrit à `nwr`, errno 0.
fn fd_write(st: &mut Inst, a: &[V]) -> Result<V, String> {
    let [V::I32(fd), V::I32(iovs), V::I32(niovs), V::I32(nwr)] = a else {
        return Err("wasm : fd_write arité".into());
    };
    if *fd != 1 && *fd != 2 {
        return Ok(V::I32(8)); // EBADF
    }
    let (mut out, mut wr) = (Vec::<u8>::new(), 0u32);
    for i in 0..*niovs as usize {
        let p = *iovs as usize + i * 8;
        let (ptr, len) = (
            u32::from_le_bytes(st.mem[p..p + 4].try_into().unwrap()) as usize,
            u32::from_le_bytes(st.mem[p + 4..p + 8].try_into().unwrap())
                as usize,
        );
        if ptr + len > st.mem.len() {
            return Ok(V::I32(21)); // EFAULT
        }
        out.extend_from_slice(&st.mem[ptr..ptr + len]);
        wr += len as u32;
    }
    let w = *nwr as usize;
    if w + 4 > st.mem.len() {
        return Ok(V::I32(21));
    }
    if *fd == 1 {
        let mut s = std::io::stdout().lock();
        let _ = s.write_all(&out);
        let _ = s.flush();
    } else {
        let mut s = std::io::stderr().lock();
        let _ = s.write_all(&out);
        let _ = s.flush();
    }
    st.mem[w..w + 4].copy_from_slice(&wr.to_le_bytes());
    Ok(V::I32(0))
}

/// `proc_exit(code)` — arrêt : signalé comme erreur propre.
fn proc_exit(a: &[V]) -> Result<V, String> {
    let [V::I32(c)] = a else {
        return Err("wasm : proc_exit arité".into());
    };
    Err(format!("wasm : proc_exit {c}"))
}

/// Dispatch `(mod, name)` importée → résultat unique (arité ≤1).
/// `rt` = type wasm du résultat (0 = aucun) pour les imports Juv.
pub fn call(st: &mut Inst, md: &str, nm: &str, a: &[V], rt: u8)
    -> Result<V, String>
{
    match (md, nm) {
        ("wasi_snapshot_preview1", "fd_write") => fd_write(st, a),
        ("wasi_snapshot_preview1", "proc_exit") => proc_exit(a),
        _ => match super::imps::call(st, md, nm, a, rt) {
            Ok(Some(v)) => Ok(v),
            Ok(None) => Err(format!("wasm : import hôte inconnu « {md}.{nm} »")),
            Err(e) => Err(e),
        },
    }
}
