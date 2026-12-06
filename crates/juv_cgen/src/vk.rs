//! FFI Vulkan brut (zéro crate) : handles, structs `repr(C)`
//! strictement conformes aux en-têtes, table de pointeurs de
//! fonctions résolus via `sysdl` (vulkan-1.dll / libvulkan.so.1).
//! Le groupe compute f64 : instance→physdev→device→queue.

use std::ffi::{c_char, c_void};

pub type Dev = usize; // VkDevice (dispatchable = pointeur)
pub type U64 = u64; // handles non-dispatchables (buffer, mem…)
pub const QCOMPUTE: u32 = 0x2; // VK_QUEUE_COMPUTE_BIT
pub const STORAGE: u32 = 0x20; // VK_BUFFER_USAGE_STORAGE_BUFFER
pub const HOST_VIS: u32 = 0x2; // VK_MEMORY_PROPERTY_HOST_VISIBLE
pub const HOST_COH: u32 = 0x4; // VK_MEMORY_PROPERTY_HOST_COHERENT
pub const SH_COMPUTE: u32 = 0x20; // VK_SHADER_STAGE_COMPUTE_BIT
pub const DT_STORAGE: u32 = 7; // VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
pub const ONE_TIME: u32 = 0x1; // VK_COMMAND_BUFFER_USAGE_ONE_TIME

#[repr(C)]
pub struct AppInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub name: *const c_char,
    pub aver: u32,
    pub ename: *const c_char,
    pub ever: u32,
    pub api: u32,
}

#[repr(C)]
pub struct InstInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub app: *const AppInfo,
    pub nlay: u32,
    pub lays: *const *const c_char,
    pub next: u32,
    pub exts: *const *const c_char,
}

#[repr(C)]
pub struct QInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub family: u32,
    pub count: u32,
    pub prio: *const f32,
}

#[repr(C)]
pub struct DevInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub nq: u32,
    pub q: *const QInfo,
    pub nlay: u32,
    pub lays: *const *const c_char,
    pub next: u32,
    pub exts: *const *const c_char,
    pub feat: *const u32,
}

#[repr(C)]
pub struct BufInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub size: u64,
    pub usage: u32,
    pub share: u32,
    pub nqf: u32,
    pub qf: *const u32,
}

#[repr(C)]
pub struct MemReq {
    pub size: u64,
    pub align: u64,
    pub bits: u32,
}

#[repr(C)]
pub struct MemAlloc {
    pub stype: u32,
    pub pnext: *const c_void,
    pub size: u64,
    pub mtype: u32,
}

#[repr(C)]
pub struct ShMod {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub size: usize,
    pub code: *const u32,
}

#[repr(C)]
pub struct DslBind {
    pub binding: u32,
    pub dtype: u32,
    pub count: u32,
    pub stage: u32,
    pub imm: *const c_void,
}

#[repr(C)]
pub struct DslInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub nb: u32,
    pub binds: *const DslBind,
}

#[repr(C)]
pub struct PoolSize {
    pub dtype: u32,
    pub count: u32,
}

#[repr(C)]
pub struct PoolInfo {
    pub stype: u32,
    pub pnext: *const c_void,
    pub flags: u32,
    pub max: u32,
    pub np: u32,
    pub pools: *const PoolSize,
}

#[repr(C)]
pub struct DsAlloc {
    pub stype: u32,
    pub pnext: *const c_void,
    pub pool: U64,
    pub count: u32,
    pub layouts: *const U64,
}
