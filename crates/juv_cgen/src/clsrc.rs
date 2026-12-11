//! OpenCL C sources — compiled by the driver at runtime
//! (`clCreateProgramWithSource`+`clBuildProgram`), so no
//! PTX JIT required: the GeForce 210 (CC 1.2) accepts them.
//! Two variants: `f32`/`i32` always, `f64` behind
//! `cl_khr_fp64` (absent on 210 → never compiled there).

/// Element-wise + matmul + reduction — f32 and i32 (v0 core).
pub const SRC32: &str = r#"
__kernel void jv_add(__global const float *a, __global const float *b,
                     __global float *o, uint n) {
    size_t i = get_global_id(0);
    if (i < n) o[i] = a[i] + b[i];
}
__kernel void jv_mul(__global const float *a, __global const float *b,
                     __global float *o, uint n) {
    size_t i = get_global_id(0);
    if (i < n) o[i] = a[i] * b[i];
}
__kernel void jv_addi(__global const int *a, __global const int *b,
                      __global int *o, uint n) {
    size_t i = get_global_id(0);
    if (i < n) o[i] = a[i] + b[i];
}
__kernel void jv_muli(__global const int *a, __global const int *b,
                      __global int *o, uint n) {
    size_t i = get_global_id(0);
    if (i < n) o[i] = a[i] * b[i];
}
__kernel void jv_dot(__global const float *a, __global const float *b,
                     __global float *o, uint m, uint k, uint n) {
    size_t i = get_global_id(0);
    uint r = i / n, c = i % n;
    if (r < m) {
        float acc = 0.f;
        for (uint j = 0; j < k; j++) acc += a[r*k+j] * b[j*n+c];
        o[i] = acc;
    }
}
__kernel void jv_sum(__global const float *a, __global float *p,
                     uint n, uint chunk) {
    size_t i = get_global_id(0);
    float acc = 0.f;
    uint lo = i * chunk, hi = min(lo + chunk, n);
    for (uint j = lo; j < hi; j++) acc += a[j];
    p[i] = acc;
}
"#;

/// Same kernels in `double` — compiled only if the device
/// advertises `cl_khr_fp64` (the build would fail otherwise).
pub const SRC64: &str = r#"
#pragma OPENCL EXTENSION cl_khr_fp64 : enable
__kernel void jv_add(__global const double *a, __global const double *b,
                     __global double *o, uint n) {
    size_t i = get_global_id(0);
    if (i < n) o[i] = a[i] + b[i];
}
__kernel void jv_mul(__global const double *a, __global const double *b,
                     __global double *o, uint n) {
    size_t i = get_global_id(0);
    if (i < n) o[i] = a[i] * b[i];
}
__kernel void jv_dot(__global const double *a, __global const double *b,
                     __global double *o, uint m, uint k, uint n) {
    size_t i = get_global_id(0);
    uint r = i / n, c = i % n;
    if (r < m) {
        double acc = 0.0;
        for (uint j = 0; j < k; j++) acc += a[r*k+j] * b[j*n+c];
        o[i] = acc;
    }
}
__kernel void jv_sum(__global const double *a, __global double *p,
                     uint n, uint chunk) {
    size_t i = get_global_id(0);
    double acc = 0.0;
    uint lo = i * chunk, hi = min(lo + chunk, n);
    for (uint j = lo; j < hi; j++) acc += a[j];
    p[i] = acc;
}
"#;
