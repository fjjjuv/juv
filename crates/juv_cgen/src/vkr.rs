//! `pipe_run` : descriptor set → layout → pipeline compute →
//! command buffer → submit → wait. Chaque handle créé est
//! vérifié ; le nettoyage détruit tout ce qui a réussi.

use super::vk::*;
use super::vki::Gpu;
use super::vkt::*;
use std::ffi::c_void;

pub fn pipe_run(
    g: &Gpu,
    sm: u64,
    a: u64,
    b: u64,
    o: u64,
    ranges: [u64; 3],
    cap: usize,
) -> Option<()> {
    unsafe {
        let binds = [0, 1, 2].map(|i| DslBind {
            binding: i, dtype: DT_STORAGE, count: 1,
            stage: SH_COMPUTE, imm: std::ptr::null(),
        });
        let di = DslInfo {
            stype: 32, pnext: std::ptr::null(), flags: 0,
            nb: 3, binds: binds.as_ptr(),
        };
        let mut dsl = 0u64;
        (g.vk.cdsl)(g.dev, &di, std::ptr::null(), &mut dsl);
        if dsl == 0 {
            return None;
        }
        let ps = [PoolSize { dtype: DT_STORAGE, count: 3 }];
        let pi = PoolInfo {
            stype: 33, pnext: std::ptr::null(), flags: 0,
            max: 1, np: 1, pools: ps.as_ptr(),
        };
        let mut pool = 0u64;
        (g.vk.cpool)(g.dev, &pi, std::ptr::null(), &mut pool);
        if pool == 0 {
            (g.vk.ddsl)(g.dev, dsl, std::ptr::null());
            return None;
        }
        let dai = DsAlloc {
            stype: 34, pnext: std::ptr::null(),
            pool, count: 1, layouts: &dsl,
        };
        let mut ds = 0u64;
        if (g.vk.alloc_ds)(g.dev, &dai, &mut ds) != 0 || ds == 0 {
            (g.vk.dpool)(g.dev, pool, std::ptr::null());
            (g.vk.ddsl)(g.dev, dsl, std::ptr::null());
            return None;
        }
        let mut ws = [WriteDs {
            stype: 35, pnext: std::ptr::null(), dst: ds, bind: 0,
            elem: 0, count: 1, dtype: DT_STORAGE,
            img: std::ptr::null(), buf: std::ptr::null(), tview: std::ptr::null(),
        }; 3];
        let dbs = [(a, ranges[0]), (b, ranges[1]), (o, ranges[2])]
            .map(|(h, range)| DbInfo { buf: h, off: 0, range });
        for (i, w) in ws.iter_mut().enumerate() {
            w.bind = i as u32;
            w.buf = &dbs[i];
        }
        (g.vk.upd_ds)(g.dev, 3, ws.as_ptr(), 0, std::ptr::null());
        let pli = PlInfo {
            stype: 30, pnext: std::ptr::null(), flags: 0,
            nset: 1, sets: &dsl, npush: 0, push: std::ptr::null(),
        };
        let mut lay = 0u64;
        (g.vk.cplay)(g.dev, &pli, std::ptr::null(), &mut lay);
        let psf = PssInfo {
            stype: 18, pnext: std::ptr::null(), flags: 0,
            stage: SH_COMPUTE, module: sm,
            name: b"main\0".as_ptr().cast(), spec: std::ptr::null(),
        };
        let ci = CpInfo {
            stype: 28, pnext: std::ptr::null(), flags: 0,
            stage: psf, layout: lay, base: 0, baseix: -1,
        };
        let mut pipe = 0u64;
        (g.vk.ccpipe)(g.dev, 0, 1, &ci, std::ptr::null(), &mut pipe);
        let cpi = CpPool {
            stype: 39, pnext: std::ptr::null(), flags: 0, family: g.fam,
        };
        let mut cpool = 0u64;
        (g.vk.ccmdpool)(g.dev, &cpi, std::ptr::null(), &mut cpool);
        let cai = CbAlloc {
            stype: 40, pnext: std::ptr::null(),
            pool: cpool, level: 0, count: 1,
        };
        let mut cb: *mut c_void = std::ptr::null_mut();
        let ok = lay != 0 && pipe != 0 && cpool != 0
            && (g.vk.alloc_cb)(g.dev, &cai, &mut cb) == 0 && !cb.is_null();
        if ok {
            let bi = CbBegin {
                stype: 42, pnext: std::ptr::null(), flags: ONE_TIME,
                inherit: std::ptr::null(),
            };
            (g.vk.begin_cb)(cb, &bi);
            (g.vk.bind_pipe)(cb, 1, pipe);
            (g.vk.bind_ds)(cb, 1, lay, 0, 1, &ds, 0, std::ptr::null());
            (g.vk.dispatch)(cb, (cap / 64) as u32, 1, 1);
            (g.vk.end_cb)(cb);
            let sub = Submit {
                stype: 4, pnext: std::ptr::null(), nwait: 0,
                waits: std::ptr::null(), mask: std::ptr::null(),
                ncmd: 1, cmds: &cb, nsig: 0, sigs: std::ptr::null(),
            };
            (g.vk.qsubmit)(g.queue, 1, &sub, 0);
            (g.vk.qwait)(g.queue);
        }
        (g.vk.dpipe)(g.dev, pipe, std::ptr::null());
        (g.vk.dplay)(g.dev, lay, std::ptr::null());
        (g.vk.dcmdpool)(g.dev, cpool, std::ptr::null());
        (g.vk.dpool)(g.dev, pool, std::ptr::null());
        (g.vk.ddsl)(g.dev, dsl, std::ptr::null());
        if ok { Some(()) } else { None }
    }
}
