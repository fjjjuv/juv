//! Table des PFNs Vulkan résolus depuis `vulkan-1.dll` /
//! `libvulkan.so.1` via `sysdl` — zéro crate, zéro `Link`.
//! Un symbole manquant → `None` (le pilier compute s'abstient).

use super::sysdl;
use super::vk::*;
use super::vkt::*;
use std::ffi::c_void;
use std::path::Path;

macro_rules! p {
    ($l:expr, $n:literal) => {
        match super::sysdl::sym($l, $n) {
            x if x.is_null() => return None,
            x => unsafe { std::mem::transmute(x) },
        }
    };
}

/// PFNs — types `extern "C"` exacts des en-têtes Vulkan 1.x.
pub struct Vk {
    pub create_inst:
        unsafe extern "C" fn(*const InstInfo, *const c_void, *mut usize) -> i32,
    pub enpd: unsafe extern "C" fn(usize, *mut u32, *mut usize) -> i32,
    pub pdev_feat: unsafe extern "C" fn(usize, *mut [u32; 55]),
    pub pdev_mem: unsafe extern "C" fn(usize, *mut MemProps),
    pub pdev_prop: unsafe extern "C" fn(usize, *mut u8),
    pub qfam:
        unsafe extern "C" fn(usize, *mut u32, *mut QFam),
    pub create_dev:
        unsafe extern "C" fn(usize, *const DevInfo, *const c_void, *mut Dev) -> i32,
    pub get_queue: unsafe extern "C" fn(Dev, u32, u32, *mut usize),
    pub cbuf: unsafe extern "C" fn(Dev, *const BufInfo, *const c_void, *mut U64) -> i32,
    pub breq: unsafe extern "C" fn(Dev, U64, *mut MemReq),
    pub alloc: unsafe extern "C" fn(Dev, *const MemAlloc, *const c_void, *mut U64) -> i32,
    pub bind: unsafe extern "C" fn(Dev, U64, U64, u64) -> i32,
    pub map: unsafe extern "C" fn(Dev, U64, u64, u64, u32, *mut *mut c_void) -> i32,
    pub unmap: unsafe extern "C" fn(Dev, U64),
    pub dbuf: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub fmem: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub cshader: unsafe extern "C" fn(Dev, *const ShMod, *const c_void, *mut U64) -> i32,
    pub dshader: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub cdsl: unsafe extern "C" fn(Dev, *const DslInfo, *const c_void, *mut U64) -> i32,
    pub ddsl: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub cpool: unsafe extern "C" fn(Dev, *const PoolInfo, *const c_void, *mut U64) -> i32,
    pub dpool: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub alloc_ds: unsafe extern "C" fn(Dev, *const DsAlloc, *mut U64) -> i32,
    pub upd_ds: unsafe extern "C" fn(Dev, u32, *const WriteDs, u32, *const c_void),
    pub cplay: unsafe extern "C" fn(Dev, *const PlInfo, *const c_void, *mut U64) -> i32,
    pub dplay: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub ccpipe: unsafe extern "C" fn(Dev, U64, u32, *const CpInfo, *const c_void, *mut U64) -> i32,
    pub dpipe: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub ccmdpool: unsafe extern "C" fn(Dev, *const CpPool, *const c_void, *mut U64) -> i32,
    pub dcmdpool: unsafe extern "C" fn(Dev, U64, *const c_void),
    pub alloc_cb: unsafe extern "C" fn(Dev, *const CbAlloc, *mut *mut c_void) -> i32,
    pub begin_cb: unsafe extern "C" fn(*mut c_void, *const CbBegin) -> i32,
    pub bind_pipe: unsafe extern "C" fn(*mut c_void, u32, U64),
    pub bind_ds: unsafe extern "C" fn(*mut c_void, u32, U64, u32, u32, *const U64, u32, *const u32),
    pub dispatch: unsafe extern "C" fn(*mut c_void, u32, u32, u32),
    pub end_cb: unsafe extern "C" fn(*mut c_void) -> i32,
    pub qsubmit: unsafe extern "C" fn(usize, u32, *const Submit, U64) -> i32,
    pub qwait: unsafe extern "C" fn(usize) -> i32,
    pub ddev: unsafe extern "C" fn(Dev, *const c_void),
    pub dinst: unsafe extern "C" fn(usize, *const c_void),
    // T4 : copies staging↔device, barrières, fences async.
    pub cmd_copy: unsafe extern "C" fn(*mut c_void, U64, U64, u32, *const BufCopy),
    pub pipe_bar: unsafe extern "C" fn(*mut c_void, u32, u32, u32, u32, *const MemBarrier, u32, *const c_void, u32, *const c_void),
    pub cfence: unsafe extern "C" fn(Dev, *const FenceInfo, *const c_void, *mut U64) -> i32,
    pub wfences: unsafe extern "C" fn(Dev, u32, *const U64, u32, u64) -> i32,
    pub dfence: unsafe extern "C" fn(Dev, U64, *const c_void),
}

#[repr(C)] #[derive(Clone, Copy)]
pub struct QFam {
    pub flags: u32,
    pub count: u32,
    pub tbits: u32,
    pub w: u32,
    pub h: u32,
    pub d: u32,
}

#[repr(C)]
pub struct MemProps {
    pub ntypes: u32,
    pub types: [u64; 32], // {propFlags u32, heapIndex u32}
    pub nheaps: u32,
    pub heaps: [u64; 32], // {size u64, flags u32, pad}
}

/// Charge la lib Vulkan ; `None` = GPU absent (palier CPU).
pub fn load() -> Option<Vk> {
    for n in ["vulkan-1", "vulkan-1.dll", "libvulkan.so.1", "libvulkan.so", "libvulkan.dylib", "libvulkan.1.dylib"] {
        let h = sysdl::open(&Path::new(n));
        if h.is_null() {
            continue;
        }
        return Some(Vk {
            create_inst: p!(h, "vkCreateInstance"),
            enpd: p!(h, "vkEnumeratePhysicalDevices"),
            pdev_feat: p!(h, "vkGetPhysicalDeviceFeatures"),
            pdev_mem: p!(h, "vkGetPhysicalDeviceMemoryProperties"),
            pdev_prop: p!(h, "vkGetPhysicalDeviceProperties"),
            qfam: p!(h, "vkGetPhysicalDeviceQueueFamilyProperties"),
            create_dev: p!(h, "vkCreateDevice"),
            get_queue: p!(h, "vkGetDeviceQueue"),
            cbuf: p!(h, "vkCreateBuffer"),
            breq: p!(h, "vkGetBufferMemoryRequirements"),
            alloc: p!(h, "vkAllocateMemory"),
            bind: p!(h, "vkBindBufferMemory"),
            map: p!(h, "vkMapMemory"),
            unmap: p!(h, "vkUnmapMemory"),
            dbuf: p!(h, "vkDestroyBuffer"),
            fmem: p!(h, "vkFreeMemory"),
            cshader: p!(h, "vkCreateShaderModule"),
            dshader: p!(h, "vkDestroyShaderModule"),
            cdsl: p!(h, "vkCreateDescriptorSetLayout"),
            ddsl: p!(h, "vkDestroyDescriptorSetLayout"),
            cpool: p!(h, "vkCreateDescriptorPool"),
            dpool: p!(h, "vkDestroyDescriptorPool"),
            alloc_ds: p!(h, "vkAllocateDescriptorSets"),
            upd_ds: p!(h, "vkUpdateDescriptorSets"),
            cplay: p!(h, "vkCreatePipelineLayout"),
            dplay: p!(h, "vkDestroyPipelineLayout"),
            ccpipe: p!(h, "vkCreateComputePipelines"),
            dpipe: p!(h, "vkDestroyPipeline"),
            ccmdpool: p!(h, "vkCreateCommandPool"),
            dcmdpool: p!(h, "vkDestroyCommandPool"),
            alloc_cb: p!(h, "vkAllocateCommandBuffers"),
            begin_cb: p!(h, "vkBeginCommandBuffer"),
            bind_pipe: p!(h, "vkCmdBindPipeline"),
            bind_ds: p!(h, "vkCmdBindDescriptorSets"),
            dispatch: p!(h, "vkCmdDispatch"),
            end_cb: p!(h, "vkEndCommandBuffer"),
            qsubmit: p!(h, "vkQueueSubmit"),
            qwait: p!(h, "vkQueueWaitIdle"),
            ddev: p!(h, "vkDestroyDevice"),
            dinst: p!(h, "vkDestroyInstance"),
            cmd_copy: p!(h, "vkCmdCopyBuffer"),
            pipe_bar: p!(h, "vkCmdPipelineBarrier"),
            cfence: p!(h, "vkCreateFence"),
            wfences: p!(h, "vkWaitForFences"),
            dfence: p!(h, "vkDestroyFence"),
        });
    }
    None
}
