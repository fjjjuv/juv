//! Sources MSL (Metal Shading Language) — compilées par le
//! pilote à l'exécution (`newLibraryWithSource:`), donc aucun
//! toolchain requis : même logique que `clsrc` (f32/i32 toujours,
//! `f64` en source séparée — beaucoup de GPU Apple n'ont pas le
//! fp64 : le build échoue alors → `lib64` = 0 → abstention).

/// Element-wise + matmul + réduction — f32 et i32.
pub const SRC32: &str = r#"
#include <metal_stdlib>
using namespace metal;
kernel void jv_add(device const float *a [[buffer(0)]],
                   device const float *b [[buffer(1)]],
                   device float *o [[buffer(2)]],
                   constant uint &n [[buffer(3)]],
                   uint i [[thread_position_in_grid]]) {
    if (i < n) o[i] = a[i] + b[i];
}
kernel void jv_mul(device const float *a [[buffer(0)]],
                   device const float *b [[buffer(1)]],
                   device float *o [[buffer(2)]],
                   constant uint &n [[buffer(3)]],
                   uint i [[thread_position_in_grid]]) {
    if (i < n) o[i] = a[i] * b[i];
}
kernel void jv_addi(device const int *a [[buffer(0)]],
                    device const int *b [[buffer(1)]],
                    device int *o [[buffer(2)]],
                    constant uint &n [[buffer(3)]],
                    uint i [[thread_position_in_grid]]) {
    if (i < n) o[i] = a[i] + b[i];
}
kernel void jv_muli(device const int *a [[buffer(0)]],
                    device const int *b [[buffer(1)]],
                    device int *o [[buffer(2)]],
                    constant uint &n [[buffer(3)]],
                    uint i [[thread_position_in_grid]]) {
    if (i < n) o[i] = a[i] * b[i];
}
kernel void jv_dot(device const float *a [[buffer(0)]],
                   device const float *b [[buffer(1)]],
                   device float *o [[buffer(2)]],
                   constant uint &m [[buffer(3)]],
                   constant uint &k [[buffer(4)]],
                   constant uint &n [[buffer(5)]],
                   uint i [[thread_position_in_grid]]) {
    uint r = i / n, c = i % n;
    if (r < m) {
        float acc = 0.f;
        for (uint j = 0; j < k; j++) acc += a[r*k+j] * b[j*n+c];
        o[i] = acc;
    }
}
kernel void jv_sum(device const float *a [[buffer(0)]],
                   device float *p [[buffer(1)]],
                   constant uint &n [[buffer(2)]],
                   constant uint &chunk [[buffer(3)]],
                   uint i [[thread_position_in_grid]]) {
    float acc = 0.f;
    uint lo = i * chunk, hi = min(lo + chunk, n);
    for (uint j = lo; j < hi; j++) acc += a[j];
    p[i] = acc;
}
"#;

/// Mêmes kernels en `double` — compilé seulement si le device
/// l'accepte (fp64 absent de la plupart des GPU Apple).
pub const SRC64: &str = r#"
#include <metal_stdlib>
using namespace metal;
kernel void jv_add(device const double *a [[buffer(0)]],
                   device const double *b [[buffer(1)]],
                   device double *o [[buffer(2)]],
                   constant uint &n [[buffer(3)]],
                   uint i [[thread_position_in_grid]]) {
    if (i < n) o[i] = a[i] + b[i];
}
kernel void jv_mul(device const double *a [[buffer(0)]],
                   device const double *b [[buffer(1)]],
                   device double *o [[buffer(2)]],
                   constant uint &n [[buffer(3)]],
                   uint i [[thread_position_in_grid]]) {
    if (i < n) o[i] = a[i] * b[i];
}
kernel void jv_dot(device const double *a [[buffer(0)]],
                   device const double *b [[buffer(1)]],
                   device double *o [[buffer(2)]],
                   constant uint &m [[buffer(3)]],
                   constant uint &k [[buffer(4)]],
                   constant uint &n [[buffer(5)]],
                   uint i [[thread_position_in_grid]]) {
    uint r = i / n, c = i % n;
    if (r < m) {
        double acc = 0.0;
        for (uint j = 0; j < k; j++) acc += a[r*k+j] * b[j*n+c];
        o[i] = acc;
    }
}
kernel void jv_sum(device const double *a [[buffer(0)]],
                   device double *p [[buffer(1)]],
                   constant uint &n [[buffer(2)]],
                   constant uint &chunk [[buffer(3)]],
                   uint i [[thread_position_in_grid]]) {
    double acc = 0.0;
    uint lo = i * chunk, hi = min(lo + chunk, n);
    for (uint j = lo; j < hi; j++) acc += a[j];
    p[i] = acc;
}
"#;
