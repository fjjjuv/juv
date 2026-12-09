//! PTX — kernel matmul : 1 thread / élément `o[r,c]`, boucle `k`
//! série + `fma.rn`. Naïf mais correct sur tout CC ≥ 3.0 ; le
//! tiling est une optimisation ultérieure possible.

/// `dot(ty, name)` — `o[r,c] = Σ_j a[r,j]·b[j,c]` en `ty` (f32/f64).
pub fn dot(ty: &str, name: &str) -> String {
    let sz = if ty == "f64" { 3 } else { 2 };
    let zero = if ty == "f64" { "0d0000000000000000" } else { "0f00000000" };
    format!(
        r#"
.visible .entry {name}(
    .param .u64 .ptr, .param .u64 .ptr, .param .u64 .ptr,
    .param .u64 .ptr, .param .u64 .ptr, .param .u64 .ptr)
{{
    .reg .pred %p<3>;
    .reg .b64 %rd<24>;
    .reg .b32 %r<8>;
    .reg .{ty} %t<5>;
    ld.param.u64 %rd1, [{name}_param_0];   // a
    ld.param.u64 %rd2, [{name}_param_1];   // b
    ld.param.u64 %rd3, [{name}_param_2];   // o
    ld.param.u64 %rd4, [{name}_param_3];   // m
    ld.param.u64 %rd5, [{name}_param_4];   // k
    ld.param.u64 %rd6, [{name}_param_5];   // n
    mov.u32 %r1, %ctaid.x;
    mov.u32 %r2, %ntid.x;
    mov.u32 %r3, %tid.x;
    mad.lo.s32 %r4, %r1, %r2, %r3;
    cvt.u64.u32 %rd7, %r4;                 // i = r*n+c
    div.u64 %rd8, %rd7, %rd6;              // r
    mul.lo.u64 %rd9, %rd8, %rd6;
    sub.u64 %rd10, %rd7, %rd9;             // c
    setp.lt.u64 %p1, %rd8, %rd4;
    @!%p1 bra $L1;
    mov.{ty} %t1, {zero};
    mov.u64 %rd11, 0;                      // j
$L2:
    setp.lt.u64 %p2, %rd11, %rd5;
    @!%p2 bra $L3;
    mul.lo.u64 %rd12, %rd8, %rd5;
    add.u64 %rd12, %rd12, %rd11;
    shl.b64 %rd13, %rd12, {sz};
    add.u64 %rd14, %rd1, %rd13;
    ld.global.{ty} %t2, [%rd14];
    mul.lo.u64 %rd15, %rd11, %rd6;
    add.u64 %rd15, %rd15, %rd10;
    shl.b64 %rd16, %rd15, {sz};
    add.u64 %rd17, %rd2, %rd16;
    ld.global.{ty} %t3, [%rd17];
    fma.rn.{ty} %t1, %t2, %t3, %t1;
    add.u64 %rd11, %rd11, 1;
    bra $L2;
$L3:
    shl.b64 %rd18, %rd7, {sz};
    add.u64 %rd19, %rd3, %rd18;
    st.global.{ty} [%rd19], %t1;
$L1:
    ret;
}}
"#
    )
}
