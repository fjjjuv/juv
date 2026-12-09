//! Table des PFNs OpenCL 1.1 + constantes — résolus via `sysdl`
//! depuis le handle de lib. Un symbole manquant → `None` (le
//! stub ICD `nvopencl.dll` est ainsi rejeté avant usage).

use std::ffi::c_void;

pub const CL_DEVICE_TYPE_GPU: u64 = 1 << 2;
pub const CL_MEM_READ_WRITE: u64 = 1;
pub const CL_PROGRAM_BUILD_LOG: u32 = 0x1183;
pub const CL_DEVICE_NAME: u32 = 0x102B;
pub const CL_DEVICE_EXTENSIONS: u32 = 0x103F;

macro_rules! p {
    ($l:expr, $n:literal) => {
        match super::sysdl::sym($l, $n) {
            x if x.is_null() => return None,
            x => unsafe { std::mem::transmute(x) },
        }
    };
}

/// PFNs OpenCL 1.1 — ABI `extern "C"` stable (ICD).
pub struct Cl {
    pub plats: unsafe extern "C" fn(u32, *mut usize, *mut u32) -> i32,
    pub devs: unsafe extern "C" fn(usize, u64, u32, *mut usize, *mut u32) -> i32,
    pub dinfo: unsafe extern "C" fn(usize, u32, usize, *mut c_void, *mut usize) -> i32,
    pub cctx: unsafe extern "C" fn(*const usize, u32, *const usize, *const c_void, *mut c_void, *mut i32) -> usize,
    pub cqueue: unsafe extern "C" fn(usize, usize, u64, *mut i32) -> usize,
    pub cprog: unsafe extern "C" fn(usize, u32, *const *const u8, *const usize, *mut i32) -> usize,
    pub build: unsafe extern "C" fn(usize, u32, *const usize, *const u8, *const c_void, *mut c_void) -> i32,
    pub pbinfo: unsafe extern "C" fn(usize, usize, u32, usize, *mut c_void, *mut usize) -> i32,
    pub ckern: unsafe extern "C" fn(usize, *const u8, *mut i32) -> usize,
    pub sarg: unsafe extern "C" fn(usize, u32, usize, *const c_void) -> i32,
    pub cbuf: unsafe extern "C" fn(usize, u64, usize, *mut c_void, *mut i32) -> usize,
    pub wbuf: unsafe extern "C" fn(usize, usize, u32, usize, usize, *const c_void, u32, *const c_void, *mut c_void) -> i32,
    pub rbuf: unsafe extern "C" fn(usize, usize, u32, usize, usize, *mut c_void, u32, *const c_void, *mut c_void) -> i32,
    pub ndr: unsafe extern "C" fn(usize, usize, u32, *const usize, *const usize, *const usize, u32, *const c_void, *mut c_void) -> i32,
    pub finish: unsafe extern "C" fn(usize) -> i32,
    pub rmem: unsafe extern "C" fn(usize) -> i32,
    pub rker: unsafe extern "C" fn(usize) -> i32,
    pub rprog: unsafe extern "C" fn(usize) -> i32,
}

/// Résout les PFNs ; `None` = un symbole `cl*` manque (stub ICD).
pub fn load_pfns(h: *mut c_void) -> Option<Cl> {
    Some(Cl {
        plats: p!(h, "clGetPlatformIDs"),
        devs: p!(h, "clGetDeviceIDs"),
        dinfo: p!(h, "clGetDeviceInfo"),
        cctx: p!(h, "clCreateContext"),
        cqueue: p!(h, "clCreateCommandQueue"),
        cprog: p!(h, "clCreateProgramWithSource"),
        build: p!(h, "clBuildProgram"),
        pbinfo: p!(h, "clGetProgramBuildInfo"),
        ckern: p!(h, "clCreateKernel"),
        sarg: p!(h, "clSetKernelArg"),
        cbuf: p!(h, "clCreateBuffer"),
        wbuf: p!(h, "clEnqueueWriteBuffer"),
        rbuf: p!(h, "clEnqueueReadBuffer"),
        ndr: p!(h, "clEnqueueNDRangeKernel"),
        finish: p!(h, "clFinish"),
        rmem: p!(h, "clReleaseMemObject"),
        rker: p!(h, "clReleaseKernel"),
        rprog: p!(h, "clReleaseProgram"),
    })
}
