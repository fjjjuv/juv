//! Suite des structs Vulkan (scindé de `vk.rs`, règle 150).

use super::vk::U64;
use std::ffi::{c_char, c_void};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteDs {
    pub stype: u32,
    pub pnext: *const c_void,
    pub dst: U64,
    pub bind: u32,
    pub elem: u32,
    pub count: u32,
    pub dtype: u32,
    pub img: *const c_void,
    pub buf: *const DbInfo,
    pub tview: *const c_void,
}

#[repr(C)]
pub struct DbInfo {
    pub buf: U64,
    pub off: u64,
    pub range: u64,
}

#[repr(C)]
pub struct PlInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub nset: u32,
    pub sets: *const U64,
    pub npush: u32,
    pub push: *const c_void,
}

#[repr(C)]
pub struct PssInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub stage: u32,
    pub module: U64,
    pub name: *const c_char,
    pub spec: *const c_void,
}

#[repr(C)]
pub struct CpInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub stage: PssInfo,
    pub layout: U64,
    pub base: U64,
    pub baseix: i32,
}

#[repr(C)]
pub struct CpPool {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub family: u32,
}

#[repr(C)]
pub struct CbAlloc {
    pub stype: u32,
    pub pnext: *const c_void,
    pub pool: U64,
    pub level: u32,
    pub count: u32,
}

#[repr(C)]
pub struct CbBegin {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub inherit: *const c_void,
}

#[repr(C)]
pub struct Submit {
    pub stype: u32,
    pub pnext: *const c_void,
    pub nwait: u32,
    pub waits: *const U64,
    pub mask: *const u32,
    pub ncmd: u32,
    pub cmds: *const *mut c_void,
    pub nsig: u32,
    pub sigs: *const U64,
}

/// `VkPhysicalDeviceProperties` — décodée par offset plutôt que
/// struct (le champ `limits` varie selon les versions) : tampon
/// fixe rempli par le driver, `deviceName` à l'offset 20 (5 u32 :
/// api, driver, vendor, device, type).
pub const PDEV_BUF: usize = 1024;
pub const PDEV_NAME_OFF: usize = 20;

// --- T4 : staging device-local + async/fences ---

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufCopy {
    pub src: u64,
    pub dst: u64,
    pub size: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemBarrier {
    pub stype: u32, // 46 = MEMORY_BARRIER
    pub pnext: *const c_void,
    pub src: u32, // access masks
    pub dst: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FenceInfo {
    pub stype: u32, // 8 = FENCE_CREATE_INFO
    pub pnext: *const c_void,
    pub flags: u32,
}

pub const DEV_LOCAL: u32 = 0x1; // VK_MEMORY_PROPERTY_DEVICE_LOCAL
pub const COPY_SRC: u32 = 0x1; // VK_BUFFER_USAGE_TRANSFER_SRC
pub const COPY_DST: u32 = 0x2; // VK_BUFFER_USAGE_TRANSFER_DST
pub const ST_TRANSFER: u32 = 0x1000; // VK_PIPELINE_STAGE_TRANSFER
pub const ST_COMPUTE: u32 = 0x800; // VK_PIPELINE_STAGE_COMPUTE_SHADER
pub const A_TR_WRITE: u32 = 0x1000; // VK_ACCESS_TRANSFER_WRITE
pub const A_TR_READ: u32 = 0x800; // VK_ACCESS_TRANSFER_READ
pub const A_SH_READ: u32 = 0x20; // VK_ACCESS_SHADER_READ
pub const A_SH_WRITE: u32 = 0x40; // VK_ACCESS_SHADER_WRITE
