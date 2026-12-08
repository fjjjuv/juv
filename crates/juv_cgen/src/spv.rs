//! SPIR-V minimal émis à la main (zéro glslang) : compute shader
//! `out[i] = a[i] OP b[i]` sur `double`, 3 storage buffers
//! (binding 0/1/2), `local_size_x = 64`. `mul` choisit FAdd/FMul.

pub(super) fn sw(s: &str) -> Vec<u32> {
    // Chaîne SPIR-V : mots u32 LE terminés par un mot à NUL (pad).
    let b = s.as_bytes();
    let n = (b.len() + 4) / 4;
    let mut v = vec![0u32; n];
    for (i, &c) in b.iter().enumerate() {
        v[i / 4] |= (c as u32) << (8 * (i % 4));
    }
    v
}

pub(super) fn ins(v: &mut Vec<u32>, op: u16, ops: &[u32]) {
    v.push(((1 + ops.len() as u32) << 16) | op as u32);
    v.extend_from_slice(ops);
}

/// Module complet (mots u32, magic compris).
pub fn shader(mul: bool) -> Vec<u32> {
    let mut v = vec![0x0723_0203, 0x0001_0000, 0, 64, 0];
    ins(&mut v, 17, &[1]); // OpCapability Shader
    ins(&mut v, 17, &[10]); // OpCapability Float64
    ins(&mut v, 14, &[0, 1]); // MemoryModel Logical GLSL450
    // OpEntryPoint GLCompute %1 "main" %3(gid)
    let mut e = vec![5, 1];
    e.extend_from_slice(&sw("main"));
    e.push(3);
    ins(&mut v, 15, &e);
    ins(&mut v, 16, &[1, 17, 64, 1, 1]); // LocalSize 64,1,1
    ins(&mut v, 71, &[3, 11, 28]); // Decorate gid BuiltIn GlobalInvocationId
    ins(&mut v, 71, &[10, 5, 8]); // rt ArrayStride 8
    ins(&mut v, 71, &[11, 3]); // st BufferBlock (storage buffer)
    ins(&mut v, 72, &[11, 0, 0, 0]); // MemberDecorate st.0 Offset 0
    ins(&mut v, 71, &[20, 34, 0]); // varA DescriptorSet 0
    ins(&mut v, 71, &[20, 33, 0]); // varA Binding 0
    ins(&mut v, 71, &[21, 34, 0]); // varB DescriptorSet 0
    ins(&mut v, 71, &[21, 33, 1]); // varB Binding 1
    ins(&mut v, 71, &[22, 34, 0]); // varO DescriptorSet 0
    ins(&mut v, 71, &[22, 33, 2]); // varO Binding 2
    ins(&mut v, 19, &[2]); // %2 void
    ins(&mut v, 33, &[4, 2]); // %4 fn(void)
    ins(&mut v, 21, &[5, 32, 0]); // %5 u32
    ins(&mut v, 23, &[6, 5, 3]); // %6 vec3u
    ins(&mut v, 32, &[7, 1, 6]); // %7 *in vec3u
    ins(&mut v, 59, &[7, 3, 1]); // %3 gid = var *in Input
    ins(&mut v, 22, &[8, 64]); // %8 f64
    ins(&mut v, 29, &[10, 8]); // %10 rtarr f64
    ins(&mut v, 30, &[11, 10]); // %11 struct{rtarr}
    ins(&mut v, 32, &[12, 2, 11]); // %12 *st Uniform
    ins(&mut v, 59, &[12, 20, 2]); // %20 varA Uniform
    ins(&mut v, 59, &[12, 21, 2]); // %21 varB Uniform
    ins(&mut v, 59, &[12, 22, 2]); // %22 varO Uniform
    ins(&mut v, 32, &[13, 2, 8]); // %13 *f64 Uniform
    ins(&mut v, 32, &[14, 1, 5]); // %14 *u32 Input
    ins(&mut v, 43, &[5, 15, 0]); // %15 u32 0
    ins(&mut v, 54, &[2, 1, 0, 4]); // OpFunction %1 : void()
    ins(&mut v, 248, &[30]); // OpLabel %30
    ins(&mut v, 61, &[6, 31, 3]); // %31 = load gid
    ins(&mut v, 81, &[5, 32, 31, 0]); // %32 i = gid.x
    ins(&mut v, 65, &[13, 33, 20, 15, 32]); // %33 = &a[i]
    ins(&mut v, 61, &[8, 34, 33]); // %34 = load f64 a[i]
    ins(&mut v, 65, &[13, 35, 21, 15, 32]); // %35 = &b[i]
    ins(&mut v, 61, &[8, 36, 35]); // %36 = load f64 b[i]
    ins(&mut v, if mul { 133 } else { 129 }, &[8, 37, 34, 36]); // FAdd/FMul
    ins(&mut v, 65, &[13, 38, 22, 15, 32]); // %38 = &o[i]
    ins(&mut v, 62, &[38, 37]); // store o[i]
    ins(&mut v, 253, &[]); // OpReturn
    ins(&mut v, 56, &[]); // OpFunctionEnd
    v
}

/// Variante **i32** : `out[i] = a[i] OP b[i]` sur des entiers 32
/// bits signés — pas de `Float64` (cap gratuit), `IAdd`/`IMul`,
/// `ArrayStride 4`. Même topologie que `shader`.
pub fn shader_i(mul: bool) -> Vec<u32> {
    let mut v = vec![0x0723_0203, 0x0001_0000, 0, 64, 0];
    ins(&mut v, 17, &[1]); // OpCapability Shader
    ins(&mut v, 14, &[0, 1]); // MemoryModel Logical GLSL450
    let mut e = vec![5, 1];
    e.extend_from_slice(&sw("main"));
    e.push(3);
    ins(&mut v, 15, &e);
    ins(&mut v, 16, &[1, 17, 64, 1, 1]); // LocalSize 64,1,1
    ins(&mut v, 71, &[3, 11, 28]); // gid BuiltIn GlobalInvocationId
    ins(&mut v, 71, &[10, 5, 4]); // rt ArrayStride 4
    ins(&mut v, 71, &[11, 3]); // st BufferBlock
    ins(&mut v, 72, &[11, 0, 0, 0]); // MemberDecorate st.0 Offset 0
    ins(&mut v, 71, &[20, 34, 0]); // varA set 0
    ins(&mut v, 71, &[20, 33, 0]); // varA binding 0
    ins(&mut v, 71, &[21, 34, 0]); // varB set 0
    ins(&mut v, 71, &[21, 33, 1]); // varB binding 1
    ins(&mut v, 71, &[22, 34, 0]); // varO set 0
    ins(&mut v, 71, &[22, 33, 2]); // varO binding 2
    ins(&mut v, 19, &[2]); // %2 void
    ins(&mut v, 33, &[4, 2]); // %4 fn(void)
    ins(&mut v, 21, &[5, 32, 0]); // %5 u32
    ins(&mut v, 23, &[6, 5, 3]); // %6 vec3u
    ins(&mut v, 32, &[7, 1, 6]); // %7 *in vec3u
    ins(&mut v, 59, &[7, 3, 1]); // %3 gid
    ins(&mut v, 21, &[8, 32, 1]); // %8 i32 (signé)
    ins(&mut v, 29, &[10, 8]); // %10 rtarr i32
    ins(&mut v, 30, &[11, 10]); // %11 struct{rtarr}
    ins(&mut v, 32, &[12, 2, 11]); // %12 *st Uniform
    ins(&mut v, 59, &[12, 20, 2]); // %20 varA
    ins(&mut v, 59, &[12, 21, 2]); // %21 varB
    ins(&mut v, 59, &[12, 22, 2]); // %22 varO
    ins(&mut v, 32, &[13, 2, 8]); // %13 *i32 Uniform
    ins(&mut v, 32, &[14, 1, 5]); // %14 *u32 Input
    ins(&mut v, 43, &[5, 15, 0]); // %15 u32 0
    ins(&mut v, 54, &[2, 1, 0, 4]); // OpFunction %1
    ins(&mut v, 248, &[30]); // %30 entry
    ins(&mut v, 61, &[6, 31, 3]); // %31 = load gid
    ins(&mut v, 81, &[5, 32, 31, 0]); // %32 i = gid.x
    ins(&mut v, 65, &[13, 33, 20, 15, 32]); // %33 = &a[i]
    ins(&mut v, 61, &[8, 34, 33]); // %34 = a[i]
    ins(&mut v, 65, &[13, 35, 21, 15, 32]); // %35 = &b[i]
    ins(&mut v, 61, &[8, 36, 35]); // %36 = b[i]
    ins(&mut v, if mul { 132 } else { 128 }, &[8, 37, 34, 36]); // IAdd/IMul
    ins(&mut v, 65, &[13, 38, 22, 15, 32]); // %38 = &o[i]
    ins(&mut v, 62, &[38, 37]); // store o[i]
    ins(&mut v, 253, &[]); // OpReturn
    ins(&mut v, 56, &[]); // OpFunctionEnd
    v
}
