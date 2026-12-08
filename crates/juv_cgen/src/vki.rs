//! Init Vulkan : instance → physdev avec file compute +
//! `shaderFloat64` → device logique → queue. Chaque échec →
//! `None` (le palier CPU reprend la main — jamais de panique).

use super::vk::*;
use super::vko::{MemProps, QFam, Vk};
use super::vkt::{DEV_LOCAL, PDEV_NAME_OFF};

pub struct Gpu {
    pub vk: Vk,
    pub inst: usize,
    pub dev: usize,
    pub queue: usize,
    pub mp: MemProps,
    pub fam: u32,
    pub name: String,
}

impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            (self.vk.ddev)(self.dev, std::ptr::null());
            (self.vk.dinst)(self.inst, std::ptr::null());
        }
    }
}

/// Cherche un type mémoire HOST_VISIBLE|HOST_COHERENT admis par
/// `bits` (masque de `VkMemoryRequirements`).
pub fn mtype(mp: &MemProps, bits: u32) -> Option<u32> {
    for i in 0..mp.ntypes.min(32) {
        let flags = mp.types[i as usize] as u32;
        if bits & (1 << i) != 0 && flags & (HOST_VIS | HOST_COH) == (HOST_VIS | HOST_COH) {
            return Some(i);
        }
    }
    None
}

/// Type mémoire **DEVICE_LOCAL** admis par `bits` (chemin staging
/// T4 — `None` sur mémoire unifiée : le palier direct convient).
pub fn mtype_dl(mp: &MemProps, bits: u32) -> Option<u32> {
    for i in 0..mp.ntypes.min(32) {
        let flags = mp.types[i as usize] as u32;
        if bits & (1 << i) != 0 && flags & DEV_LOCAL == DEV_LOCAL
            && flags & HOST_VIS == 0
        {
            return Some(i);
        }
    }
    None
}

pub fn init() -> Option<Gpu> {
    let vk = super::vko::load()?;
    unsafe {
        let app = AppInfo {
            stype: 0,
            pnext: std::ptr::null(),
            name: b"juv\0".as_ptr().cast(),
            aver: 1,
            ename: b"juv\0".as_ptr().cast(),
            ever: 1,
            api: 1 << 22, // VK_API_VERSION_1_0
        };
        let ici = InstInfo {
            stype: 1,
            pnext: std::ptr::null(),
            flags: 0,
            app: &app,
            nlay: 0,
            lays: std::ptr::null(),
            next: 0,
            exts: std::ptr::null(),
        };
        let mut inst = 0usize;
        if (vk.create_inst)(&ici, std::ptr::null(), &mut inst) != 0 {
            return None;
        }
        let mut n = 0u32;
        if (vk.enpd)(inst, &mut n, std::ptr::null_mut()) != 0 || n == 0 {
            (vk.dinst)(inst, std::ptr::null());
            return None;
        }
        let mut devs = vec![0usize; n as usize];
        (vk.enpd)(inst, &mut n, devs.as_mut_ptr());
        // Physdev : file COMPUTE + feature shaderFloat64 (index 10).
        let mut pick = None;
        for pd in devs {
            let mut feat = [0u32; 55];
            (vk.pdev_feat)(pd, &mut feat);
            if feat[10] == 0 {
                continue;
            }
            let mut qc = 0u32;
            (vk.qfam)(pd, &mut qc, std::ptr::null_mut());
            let mut fams = vec![QFam { flags: 0, count: 0, tbits: 0, w: 0, h: 0, d: 0 }; qc as usize];
            (vk.qfam)(pd, &mut qc, fams.as_mut_ptr());
            if let Some(qi) = fams.iter().position(|f| f.flags & QCOMPUTE != 0) {
                pick = Some((pd, qi as u32));
                break;
            }
        }
        let (pdev, fam) = pick?;
        let mut feat_on = [0u32; 55];
        feat_on[10] = 1; // shaderFloat64
        let prio = 1.0f32;
        let qi = QInfo {
            stype: 2, pnext: std::ptr::null(), flags: 0,
            family: fam, count: 1, prio: &prio,
        };
        let di = DevInfo {
            stype: 3, pnext: std::ptr::null(), flags: 0,
            nq: 1, q: &qi, nlay: 0, lays: std::ptr::null(),
            next: 0, exts: std::ptr::null(), feat: feat_on.as_ptr(),
        };
        let mut dev = 0usize;
        if (vk.create_dev)(pdev, &di, std::ptr::null(), &mut dev) != 0 {
            (vk.dinst)(inst, std::ptr::null());
            return None;
        }
        let mut queue = 0usize;
        (vk.get_queue)(dev, fam, 0, &mut queue);
        let mut mp = MemProps { ntypes: 0, types: [0; 32], nheaps: 0, heaps: [0; 32] };
        (vk.pdev_mem)(pdev, &mut mp);
        let mut namebuf = vec![0u8; super::vkt::PDEV_BUF];
        (vk.pdev_prop)(pdev, namebuf.as_mut_ptr());
        let nb = &namebuf[PDEV_NAME_OFF..PDEV_NAME_OFF + 256];
        let end = nb.iter().position(|&c| c == 0).unwrap_or(256);
        let name = String::from_utf8_lossy(&nb[..end]).to_string();
        Some(Gpu { vk, inst, dev, queue, mp, fam, name })
    }
}
