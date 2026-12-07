//! WASI-lite (T2) — sous-ensemble `wasi_snapshot_preview1` des
//! modules Emscripten : io stdio, horloge, aléa, argv/env vides,
//! aucun descripteur pré-ouvert. errno 0/8 EBADF/21 EFAULT/29 ESPIPE.

use super::bin::V;
use super::run::Inst;
use std::io::Write;

/// Écriture bornée → EFAULT si hors limites (WASI = mémoire 0).
fn wr(st: &mut Inst, p: i32, b: &[u8]) -> Result<(), u32> {
    let (p, Some(mem)) = (p as usize, st.mems.get_mut(0)) else {
        return Err(21);
    };
    if p + b.len() > mem.len() {
        return Err(21);
    }
    mem[p..p + b.len()].copy_from_slice(b);
    Ok(())
}

/// `fd_write(fd, iovs, niovs, nwr)` — iovecs `[ptr,len]…` vers
/// fd 1/2, nombre écrit à `nwr`.
fn fd_write(st: &mut Inst, a: &[V]) -> Result<V, String> {
    let [V::I32(fd), V::I32(iovs), V::I32(niovs), V::I32(nwr)] = a else {
        return Err("wasm : fd_write arité".into());
    };
    if *fd != 1 && *fd != 2 {
        return Ok(V::I32(8));
    }
    let (mut out, mut wr_n) = (Vec::<u8>::new(), 0u32);
    let Some(mem) = st.mems.get(0) else {
        return Ok(V::I32(21));
    };
    for i in 0..*niovs as usize {
        let p = *iovs as usize + i * 8;
        if p + 8 > mem.len() {
            return Ok(V::I32(21));
        }
        let (ptr, len) = (
            u32::from_le_bytes(mem[p..p + 4].try_into().unwrap()) as usize,
            u32::from_le_bytes(mem[p + 4..p + 8].try_into().unwrap())
                as usize,
        );
        if ptr + len > mem.len() {
            return Ok(V::I32(21));
        }
        out.extend_from_slice(&mem[ptr..ptr + len]);
        wr_n += len as u32;
    }
    let (o, e) = (std::io::stdout(), std::io::stderr());
    let mut s: Box<dyn Write> =
        if *fd == 1 { Box::new(o.lock()) } else { Box::new(e.lock()) };
    let _ = s.write_all(&out);
    let _ = s.flush();
    if wr(st, *nwr, &wr_n.to_le_bytes()).is_err() {
        return Ok(V::I32(21));
    }
    Ok(V::I32(0))
}

/// `proc_exit(code)` — arrêt propre signalé comme erreur.
fn proc_exit(a: &[V]) -> Result<V, String> {
    let [V::I32(c)] = a else {
        return Err("wasm : proc_exit arité".into());
    };
    Err(format!("wasm : proc_exit {c}"))
}

/// `environ_sizes_get`/`args_sizes_get` — vides : écrit 0,0.
fn sizes(st: &mut Inst, a: &[V]) -> Result<V, String> {
    let [V::I32(c), V::I32(s)] = a else {
        return Err("wasm : sizes_get arité".into());
    };
    let e = wr(st, *c, &0u32.to_le_bytes())
        .and_then(|_| wr(st, *s, &0u32.to_le_bytes()));
    Ok(V::I32(e.err().unwrap_or(0) as i32))
}

/// `clock_time_get(clk, prec, t)` — nanosecondes UNIX à `t`.
fn clock(st: &mut Inst, a: &[V]) -> Result<V, String> {
    let [V::I32(_), V::I64(_), V::I32(t)] = a else {
        return Err("wasm : clock_time_get arité".into());
    };
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    Ok(V::I32(wr(st, *t, &ns.to_le_bytes()).err().unwrap_or(0) as i32))
}

/// `random_get(buf, n)` — entropie sans dép : `RandomState`
/// (graine OS par process) hache un compteur, 8 octets/tour.
fn random(st: &mut Inst, a: &[V]) -> Result<V, String> {
    use std::hash::{BuildHasher, Hasher};
    let [V::I32(b), V::I32(n)] = a else {
        return Err("wasm : random_get arité".into());
    };
    let h = std::collections::hash_map::RandomState::new();
    let (mut i, mut k) = (0usize, 0u64);
    while i < *n as usize {
        let mut hh = h.build_hasher();
        hh.write_u64(k);
        let nb = (*n as usize - i).min(8);
        if wr(st, *b + i as i32, &hh.finish().to_le_bytes()[..nb]).is_err() {
            return Ok(V::I32(21));
        }
        i += nb;
        k += 1;
    }
    Ok(V::I32(0))
}

/// `fd_fdstat_get(fd, st)` — 24 octets : filetype 2 (caractère)
/// sur stdio ; EBADF sinon.
fn fdstat(st: &mut Inst, a: &[V]) -> Result<V, String> {
    let [V::I32(fd), V::I32(p)] = a else {
        return Err("wasm : fd_fdstat_get arité".into());
    };
    if !(0..=2).contains(fd) {
        return Ok(V::I32(8));
    }
    let mut b = [0u8; 24];
    b[0] = 2;
    Ok(V::I32(wr(st, *p, &b).err().unwrap_or(0) as i32))
}

/// Table WASI → `Some` si le nom est couvert, `None` sinon.
pub fn wasi(st: &mut Inst, n: &str, a: &[V]) -> Result<Option<V>, String> {
    Ok(Some(match n {
        "fd_write" => fd_write(st, a)?,
        "proc_exit" => proc_exit(a)?,
        "environ_sizes_get" | "args_sizes_get" => sizes(st, a)?,
        "environ_get" | "args_get" | "sched_yield" => {
            if a.len() > 2 { return Err("wasm : wasi arité".into()) }
            V::I32(0)
        }
        "clock_time_get" => clock(st, a)?,
        "random_get" => random(st, a)?,
        "fd_fdstat_get" => fdstat(st, a)?,
        "fd_seek" | "fd_close" | "fd_prestat_get" | "fd_prestat_dir_name" => {
            let [V::I32(fd), ..] = a else {
                return Err("wasm : wasi arité".into());
            };
            V::I32(if n == "fd_close" && (0..=2).contains(fd) { 0 }
            else if n == "fd_seek" && (0..=2).contains(fd) { 29 }
            else { 8 })
        }
        _ => return Ok(None),
    }))
}
