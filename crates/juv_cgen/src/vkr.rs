//! Runners de dispatch — `record` (cmdbuf : copies+barrières+
//! dispatch), `submit` (fence optionnelle), `drop_pipe`,
//! `pipe_run2`/`pipe_run` (bloquant). L'async `Job` vit dans
//! `vka.rs` ; `Pipe`/`setup` dans `vkj.rs`.

use super::vk::*;
use super::vki::Gpu;
use super::vkj::*;
use super::vkt::*;

/// Enregistre le cmdbuf : copies `pre` (staging→device), barrière
/// transfert→shader, dispatch, barrière shader→transfert, `post`.
pub fn record(g: &Gpu, p: &Pipe, cap: usize, pre: &[(u64, u64, u64)],
    post: &[(u64, u64, u64)])
{
    unsafe {
        let bi = CbBegin {
            stype: 42, pnext: std::ptr::null(), flags: ONE_TIME,
            inherit: std::ptr::null(),
        };
        let bar = |src: u32, dst: u32, sa: u32, da: u32| {
            let mb = MemBarrier {
                stype: 46, pnext: std::ptr::null(), src: sa, dst: da,
            };
            (g.vk.pipe_bar)(
                p.cb, src, dst, 0, 1, &mb, 0, std::ptr::null(), 0,
                std::ptr::null(),
            );
        };
        (g.vk.begin_cb)(p.cb, &bi);
        for &(s, d, sz) in pre {
            let rc = BufCopy { src: s, dst: d, size: sz };
            (g.vk.cmd_copy)(p.cb, s, d, 1, &rc);
        }
        if !pre.is_empty() {
            bar(ST_TRANSFER, ST_COMPUTE, A_TR_WRITE, A_SH_READ);
        }
        (g.vk.bind_pipe)(p.cb, 1, p.pipe);
        (g.vk.bind_ds)(p.cb, 1, p.lay, 0, 1, &p.ds, 0, std::ptr::null());
        (g.vk.dispatch)(p.cb, (cap / 64) as u32, 1, 1);
        if !post.is_empty() {
            bar(ST_COMPUTE, ST_TRANSFER, A_SH_WRITE, A_TR_READ);
        }
        for &(s, d, sz) in post {
            let rc = BufCopy { src: s, dst: d, size: sz };
            (g.vk.cmd_copy)(p.cb, s, d, 1, &rc);
        }
        (g.vk.end_cb)(p.cb);
    }
}

/// Soumet le cmdbuf enregistré ; `fence` = 0 → `qwait` bloquant
/// (chemin sync), sinon le fence est armé (chemin async `vkj`).
pub fn submit(g: &Gpu, p: &Pipe, fence: u64) -> bool {
    unsafe {
        let sub = Submit {
            stype: 4, pnext: std::ptr::null(), nwait: 0,
            waits: std::ptr::null(), mask: std::ptr::null(),
            ncmd: 1, cmds: &p.cb, nsig: 0, sigs: std::ptr::null(),
        };
        (g.vk.qsubmit)(g.queue, 1, &sub, fence) == 0
    }
}

/// Détruit tous les objets du pipeline (idempotent sur handles 0).
pub fn drop_pipe(g: &Gpu, p: Pipe) {
    unsafe {
        (g.vk.dpipe)(g.dev, p.pipe, std::ptr::null());
        (g.vk.dplay)(g.dev, p.lay, std::ptr::null());
        (g.vk.dcmdpool)(g.dev, p.cpool, std::ptr::null());
        (g.vk.dpool)(g.dev, p.pool, std::ptr::null());
        (g.vk.ddsl)(g.dev, p.dsl, std::ptr::null());
    }
}


/// Chemin bloquant complet — copies `pre`/`post` optionnelles
/// (staging). `Some(())` si tout s'est enchaîné sans erreur.
pub fn pipe_run2(
    g: &Gpu,
    sm: u64,
    a: u64,
    b: u64,
    o: u64,
    ranges: [u64; 3],
    cap: usize,
    pre: &[(u64, u64, u64)],
    post: &[(u64, u64, u64)],
) -> Option<()> {
    let p = setup(g, sm, a, b, o, ranges)?;
    record(g, &p, cap, pre, post);
    let ok = submit(g, &p, 0);
    if ok {
        unsafe {
            (g.vk.qwait)(g.queue);
        }
    }
    drop_pipe(g, p);
    if ok { Some(()) } else { None }
}

/// Version sans copies (appel historique).
pub fn pipe_run(
    g: &Gpu,
    sm: u64,
    a: u64,
    b: u64,
    o: u64,
    ranges: [u64; 3],
    cap: usize,
) -> Option<()> {
    pipe_run2(g, sm, a, b, o, ranges, cap, &[], &[])
}
