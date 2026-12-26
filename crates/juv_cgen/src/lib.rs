//! `juv_cgen` — interpreter output stage E2/H4.
//!
//! M4 traces mark **monomorphic** fns with numeric signatures
//! (`int`/`float`/`bool`); those whose body fits the supported
//! subset (`emit::emit_fn` returns `None` otherwise →
//! the call stays interpreted = C9 deopt) are generated as C,
//! compiled into a shared library by the system C compiler
//! (`cc`/`gcc`/`clang`) and loaded via FFI (`native::call`).
//! Zero external dependencies.
//!
//! Universal ABI: everything is `int64_t` — Int/Bool directly,
//! Float as bit-pattern (`juv_i2d`/`juv_d2i`), pointers to come.

mod build;
mod cl;
mod cld;
mod clfn;
mod clh;
mod clops;
mod clops2;
mod clprobe;
mod clsrc;
mod cops;
mod cops2;
mod cu;
mod cud;
mod cuprobe;
mod cuptx;
mod cuptx2;
mod emit;
mod emit_build;
mod emit_call;
mod emit_dict;
mod emit_esc;
mod emit_expr;
mod emit_for;
mod emit_idx;
mod emit_main;
mod emit_mut;
mod emit_rcomp;
mod emit_rcol;
mod emit_rec;
mod emit_ret;
mod emit_stmt;
mod emit_tail;
mod emit_vars;
mod gpu;
mod gpu2;
mod gpupick;
mod mtl;
mod mtld;
mod mtlh;
mod mtlops;
mod mtlops2;
mod mtlsrc;
mod native;
mod native_call;
mod sig;
mod spv;
mod spv2;
mod spv3;
mod spv4;
mod structs;
mod sysdl;
mod ty;
mod vk;
mod vkc;
mod vki;
mod vki32;
mod vko;
mod vkm;
mod vkj;
mod vkn;
mod vkr;
mod vka;
mod vkf;
mod vks;
mod vkt;

pub use build::{build_lib, lib_path_for};
pub use gpu::{
    dot_f64 as gpu_dot, ew_f64 as gpu_ew, ew_i32 as gpu_ewi,
    red_f64 as gpu_red,
};
pub use gpu2::{
    await_tok as gpu_await, ew_f32 as gpu_ew32, ew_f64_async as gpu_ewa,
    red_f32 as gpu_red32,
};
pub use gpupick::{device_name as gpu_device, probe as gpu_probe};
pub use cuprobe::probe as cuda_probe_report;
pub use clprobe::probe as cl_probe_report;
pub use emit::{emit_fn, Sigs};
pub use emit_main::emit_main;
pub use native::{
    foreign_sig, load_and_register, native_sig, register_foreign,
    unregister,
};
pub use structs::{register_struct, struct_fields, struct_for_keys};
pub use native_call::{call as native_call, last_err};
pub use sig::parse_sig;
pub use ty::{dkv, parse_foreign_ret, Ty};

/// Safe C name for a Juv fn: `juvf_` + alnum/underscore preserved.
/// The `juvf_` prefix can never collide with the C-level
/// internals (`juv_*` helpers, `juvimpl_*` recursion impls,
/// `juv_module_main`) — a user `def pint`/`main`/`err` stays
/// compilable (issue #15).
pub fn c_name(juv_name: &str) -> String {
    let mut s = String::from("juvf_");
    for c in juv_name.chars() {
        s.push(if c.is_ascii_alphanumeric() || c == '_' {
            c
        } else {
            '_'
        });
    }
    s
}
