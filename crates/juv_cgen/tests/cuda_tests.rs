//! CUDA probe: device detected? PTX JIT accepts sm_12?
//! Never fails — the CUDA backend stays optional.

#[test]
fn cuda_probe_report() {
    // `probe()` records each step: device/CC, mod_load
    // (the PTX JIT may refuse sm_1x on a recent driver), launch.
    eprintln!("[cuda] {}", juv_cgen::cuda_probe_report());
}

#[test]
fn opencl_probe_report() {
    // The GeForce 210 = CC 1.2: no Vulkan or PTX JIT, but a
    // pilote OpenCL 1.1 — c'est le seul fil GPU de la machine.
    eprintln!("[opencl] {}", juv_cgen::cl_probe_report());
}
