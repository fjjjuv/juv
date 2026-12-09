//! Sources PTX CUDA — `.version 6.5 .target sm_30` : acceptées par
//! le JIT des pilotes modernes (CUDA ≥9), compilables pour tout
//! device CC ≥ 3.0. La GeForce 210 (CC 1.2) est écartée en amont
//! (`cud::init` exige CC ≥ 3.0) — sm_1x n'a plus de JIT depuis
//! les pilotes 356+ (sondé : `mod_load=209` sur la matrice ISA).
//! Params `.u64` : ptrs + compteurs passés par `cuLaunchKernel`.

fn ew(op: &str, ty: &str, name: &str) -> String {
    let sz = if ty == "f64" { 3 } else { 2 }; // shl 2=4o, 3=8o
    format!(
        r#"
.visible .entry {name}(
    .param .u64 .ptr, .param .u64 .ptr,
    .param .u64 .ptr, .param .u64 .ptr)
{{
    .reg .pred %p<2>;
    .reg .b64 %rd<10>;
    .reg .b32 %r<5>;
    .reg .{ty} %t<4>;
    ld.param.u64 %rd1, [{name}_param_0];
    ld.param.u64 %rd2, [{name}_param_1];
    ld.param.u64 %rd3, [{name}_param_2];
    ld.param.u64 %rd4, [{name}_param_3];
    mov.u32 %r1, %ctaid.x;
    mov.u32 %r2, %ntid.x;
    mov.u32 %r3, %tid.x;
    mad.lo.s32 %r4, %r1, %r2, %r3;
    cvt.u64.u32 %rd5, %r4;
    setp.lt.u64 %p1, %rd5, %rd4;
    @!%p1 bra $L0;
    shl.b64 %rd6, %rd5, {sz};
    add.u64 %rd7, %rd1, %rd6;
    ld.global.{ty} %t1, [%rd7];
    add.u64 %rd8, %rd2, %rd6;
    ld.global.{ty} %t2, [%rd8];
    {op}.{ty} %t3, %t1, %t2;
    add.u64 %rd9, %rd3, %rd6;
    st.global.{ty} [%rd9], %t3;
$L0:
    ret;
}}
"#
    )
}

/// Réduction : `p[i] = Σ a[chunk]` — l'hôte somme les partiels.
fn red(ty: &str, name: &str) -> String {
    let sz = if ty == "f64" { 3 } else { 2 };
    let zero = if ty == "f64" { "0d0000000000000000" } else { "0f00000000" };
    format!(
        r#"
.visible .entry {name}(
    .param .u64 .ptr, .param .u64 .ptr,
    .param .u64 .ptr, .param .u64 .ptr)
{{
    .reg .pred %p<3>;
    .reg .b64 %rd<16>;
    .reg .b32 %r<6>;
    .reg .{ty} %t<4>;
    ld.param.u64 %rd1, [{name}_param_0];
    ld.param.u64 %rd2, [{name}_param_1];
    ld.param.u64 %rd3, [{name}_param_2];
    ld.param.u64 %rd4, [{name}_param_3];
    mov.u32 %r1, %ctaid.x;
    mov.u32 %r2, %ntid.x;
    mov.u32 %r3, %tid.x;
    mad.lo.s32 %r4, %r1, %r2, %r3;
    cvt.u64.u32 %rd5, %r4;
    setp.lt.u64 %p1, %rd5, %rd3;
    @!%p1 bra $L1;
    mul.lo.u64 %rd6, %rd5, %rd4;        // lo = gid*chunk
    add.u64 %rd7, %rd6, %rd4;           // hi = lo+chunk
    setp.lt.u64 %p2, %rd3, %rd7;        // hi = min(hi,n)
    selp.u64 %rd8, %rd3, %rd7, %p2;
    mov.{ty} %t1, {zero};
$L2:
    setp.lt.u64 %p2, %rd6, %rd8;
    @!%p2 bra $L3;
    shl.b64 %rd9, %rd6, {sz};
    add.u64 %rd10, %rd1, %rd9;
    ld.global.{ty} %t2, [%rd10];
    add.{ty} %t1, %t1, %t2;
    add.u64 %rd6, %rd6, 1;
    bra $L2;
$L3:
    shl.b64 %rd9, %rd5, {sz};
    add.u64 %rd10, %rd2, %rd9;
    st.global.{ty} [%rd10], %t1;
$L1:
    ret;
}}
"#
    )
}

/// Module PTX unique : ew f32/f64/i32 + dot f32/f64 + red f32/f64
/// (`dot` vit dans `cuptx2` — limite 150 lignes).
pub fn module() -> String {
    let mut s = String::from(".version 6.5\n.target sm_30\n.address_size 64\n");
    for (op, ty, n) in [
        ("add", "f32", "jv_add"), ("mul", "f32", "jv_mul"),
        ("add", "f64", "jv_addd"), ("mul", "f64", "jv_muld"),
        ("add", "s32", "jv_addi"), ("mul", "s32", "jv_muli"),
    ] {
        s.push_str(&ew(op, ty, n));
    }
    s.push_str(&red("f32", "jv_sum"));
    s.push_str(&red("f64", "jv_sumd"));
    s.push_str(&super::cuptx2::dot("f32", "jv_dot"));
    s.push_str(&super::cuptx2::dot("f64", "jv_dotd"));
    s
}
