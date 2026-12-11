//! CUDA probe — step-by-step report (init, device, CC, PTX JIT,
//! real launch). Exposed to the `cuda_probe` test; the same path
//! then serves the backend (`cud`).

use super::cu;
use std::ffi::c_void;

/// PTX minimal `sm_12` : `out[i] = a[i] + b[i]` en f32.
/// `.version 3.2` = ISA accepted by CUDA 6/7/8 drivers.
pub const PTX_ADD32: &str = r#"
.version 3.2
.target sm_12
.address_size 64
.visible .entry jv_add(
    .param .u64 .ptr, .param .u64 .ptr,
    .param .u64 .ptr, .param .u64 .ptr)
{
    .reg .pred %p<2>;
    .reg .b64 %rd<10>;
    .reg .b32 %r<5>;
    .reg .f32 %f<4>;
    ld.param.u64 %rd1, [jv_add_param_0];
    ld.param.u64 %rd2, [jv_add_param_1];
    ld.param.u64 %rd3, [jv_add_param_2];
    ld.param.u64 %rd4, [jv_add_param_3];
    mov.u32 %r1, %ctaid.x;
    mov.u32 %r2, %ntid.x;
    mov.u32 %r3, %tid.x;
    mad.lo.s32 %r4, %r1, %r2, %r3;
    cvt.u64.u32 %rd5, %r4;
    setp.lt.u64 %p1, %rd5, %rd4;
    @!%p1 bra $L_done;
    shl.b64 %rd6, %rd5, 2;
    add.u64 %rd7, %rd1, %rd6;
    ld.global.f32 %f1, [%rd7];
    add.u64 %rd8, %rd2, %rd6;
    ld.global.f32 %f2, [%rd8];
    add.f32 %f3, %f1, %f2;
    add.u64 %rd9, %rd3, %rd6;
    st.global.f32 [%rd9], %f3;
$L_done:
    ret;
}
"#;

/// `.version`×`.target` matrix: the driver's JIT may have
/// kept an sm_1x front-end on an old ISA (the toolkit lost
/// it, the driver sometimes not). `mod_load` sweeps the matrix.
fn ptx_for(ver: &str, tgt: &str) -> String {
    PTX_ADD32
        .replace(".version 3.2", &format!(".version {ver}"))
        .replace(".target sm_12", &format!(".target {tgt}"))
}

/// Runs the full probe; per-step diagnostic chain.
pub fn probe() -> String {
    let mut log = String::new();
    let Some(c) = cu::probe() else {
        return juv_rt::terr!("nvcuda missing or device/context unavailable", "nvcuda absent ou device/contexte indisponible");
    };
    log.push_str(&format!(
        "device={} cc={}.{}\n",
        c.name, c.cc_major, c.cc_minor
    ));
    // Matrix: first combination accepted by the JIT wins.
    let mut picked = None;
    for ver in ["1.4", "1.5", "2.0", "2.3", "3.0", "3.2", "4.0", "4.3"] {
        for tgt in ["sm_10", "sm_11", "sm_12", "sm_13"] {
            unsafe {
                let ptx =
                    std::ffi::CString::new(ptx_for(ver, tgt)).unwrap();
                let mut m = 0usize;
                let r = (c.cu.mod_load)(&mut m, ptx.as_ptr() as *const c_void);
                log.push_str(&format!("{ver}/{tgt}={r} "));
                if r != 0 {
                    log.push_str(&cu::err_str(&c.cu, r));
                    log.push(' ');
                }
                if r == 0 {
                    picked = Some(m);
                    break;
                }
            }
        }
        if picked.is_some() {
            break;
        }
    }
    let Some(m) = picked else {
        log.push_str(&juv_rt::terr!("— no accepted ISA", "— aucune ISA acceptée"));
        return log;
    };
    unsafe {
        let mut f = 0usize;
        let name = std::ffi::CString::new("jv_add").unwrap();
        let r = (c.cu.mod_fn)(&mut f, m, name.as_ptr() as *const u8);
        log.push_str(&format!("mod_fn={} ", r));
        if r != 0 {
            return log;
        }
        let a: [f32; 3] = [1.0, 2.0, 3.0];
        let b: [f32; 3] = [4.0, 5.0, 6.0];
        let (mut pa, mut pb, mut po) = (0u64, 0u64, 0u64);
        (c.cu.malloc)(&mut pa, 12);
        (c.cu.malloc)(&mut pb, 12);
        (c.cu.malloc)(&mut po, 12);
        (c.cu.h2d)(pa, a.as_ptr() as *const c_void, 12);
        (c.cu.h2d)(pb, b.as_ptr() as *const c_void, 12);
        let mut n: u64 = 3;
        let mut params: [*mut c_void; 4] = [
            &mut pa as *mut u64 as *mut c_void,
            &mut pb as *mut u64 as *mut c_void,
            &mut po as *mut u64 as *mut c_void,
            &mut n as *mut u64 as *mut c_void,
        ];
        let r = (c.cu.launch)(
            f, 1, 1, 1, 3, 1, 1, 0, 0, params.as_mut_ptr(),
            std::ptr::null_mut(),
        );
        let s = (c.cu.sync)();
        log.push_str(&format!("launch={} sync={} ", r, s));
        let mut out = [0f32; 3];
        (c.cu.d2h)(out.as_mut_ptr() as *mut c_void, po, 12);
        log.push_str(&format!("out={:?}", out));
        (c.cu.mfree)(pa);
        (c.cu.mfree)(pb);
        (c.cu.mfree)(po);
    }
    log
}
