//! Sonde CUDA : device détecté ? JIT PTX sm_12 accepté ?
//! N'échoue jamais — le backend CUDA reste optionnel.

#[test]
fn cuda_probe_report() {
    // `probe()` enregistre chaque étape : device/CC, mod_load
    // (le JIT PTX peut refuser sm_1x sur pilote récent), launch.
    eprintln!("[cuda] {}", juv_cgen::cuda_probe_report());
}

#[test]
fn opencl_probe_report() {
    // La GeForce 210 = CC 1.2 : pas de Vulkan ni JIT PTX, mais un
    // pilote OpenCL 1.1 — c'est le seul fil GPU de la machine.
    eprintln!("[opencl] {}", juv_cgen::cl_probe_report());
}
