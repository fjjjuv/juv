//! GPU hooks (cuda-ish builtins wiring).


pub(crate) fn install_gpu_hooks() {
    static GPU: std::sync::Once = std::sync::Once::new();
    GPU.call_once(|| {
        juv_rt::set_thook((
            juv_cgen::gpu_ew,
            juv_cgen::gpu_probe,
            juv_cgen::gpu_device,
            juv_cgen::gpu_dot,
            juv_cgen::gpu_red,
            juv_cgen::gpu_ewi,
            juv_cgen::gpu_ew32,
            juv_cgen::gpu_red32,
            juv_cgen::gpu_ewa,
            juv_cgen::gpu_await,
        ));
        // DX.2 — blocking builtins (sleep/run_cmd) probe the
        // `timeout` deadline via this hook (real kill for run_cmd).
        juv_rt::set_dhook(crate::deadline::hit);
    });
}

