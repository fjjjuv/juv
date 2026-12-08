//! SPIR-V **f32** (T4c) — opt-in précision réduite : `shader_f32`
//! (`o[i] = a[i] OP b[i]`, même topologie que `spv::shader` mais
//! `OpTypeFloat 32` + `ArrayStride 4`, pas de cap Float64) et
//! `reduce_f32` (passe d'arbre, miroir de `spv3::reduce`).

use super::spv::{ins, sw};

/// `out[i] = a[i] OP b[i]` f32 — `mul` choisit FAdd/FMul.
pub fn shader_f32(mul: bool) -> Vec<u32> {
    let mut v = vec![0x0723_0203, 0x0001_0000, 0, 64, 0];
    ins(&mut v, 17, &[1]); // OpCapability Shader
    ins(&mut v, 14, &[0, 1]); // MemoryModel Logical GLSL450
    let mut e = vec![5, 1];
    e.extend_from_slice(&sw("main"));
    e.push(3);
    ins(&mut v, 15, &e); // OpEntryPoint GLCompute %1 "main" %3
    ins(&mut v, 16, &[1, 17, 64, 1, 1]); // LocalSize 64,1,1
    ins(&mut v, 71, &[3, 11, 28]); // gid BuiltIn GlobalInvocationId
    ins(&mut v, 71, &[10, 5, 4]); // rt ArrayStride 4
    ins(&mut v, 71, &[11, 3]); // st BufferBlock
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
    ins(&mut v, 59, &[7, 3, 1]); // %3 gid
    ins(&mut v, 22, &[8, 32]); // %8 f32
    ins(&mut v, 29, &[10, 8]); // %10 rtarr f32
    ins(&mut v, 30, &[11, 10]); // %11 struct{rtarr}
    ins(&mut v, 32, &[12, 2, 11]); // %12 *st Uniform
    ins(&mut v, 59, &[12, 20, 2]); // %20 varA
    ins(&mut v, 59, &[12, 21, 2]); // %21 varB
    ins(&mut v, 59, &[12, 22, 2]); // %22 varO
    ins(&mut v, 32, &[13, 2, 8]); // %13 *f32 Uniform
    ins(&mut v, 32, &[14, 1, 5]); // %14 *u32 Input
    ins(&mut v, 43, &[5, 15, 0]); // %15 u32 0
    ins(&mut v, 54, &[2, 1, 0, 4]); // OpFunction %1 : void()
    ins(&mut v, 248, &[30]); // %30 entry
    ins(&mut v, 61, &[6, 31, 3]); // %31 = load gid
    ins(&mut v, 81, &[5, 32, 31, 0]); // %32 i = gid.x
    ins(&mut v, 65, &[13, 33, 20, 15, 32]); // %33 = &a[i]
    ins(&mut v, 61, &[8, 34, 33]); // %34 = a[i]
    ins(&mut v, 65, &[13, 35, 21, 15, 32]); // %35 = &b[i]
    ins(&mut v, 61, &[8, 36, 35]); // %36 = b[i]
    ins(&mut v, if mul { 133 } else { 129 }, &[8, 37, 34, 36]); // F*32
    ins(&mut v, 65, &[13, 38, 22, 15, 32]); // %38 = &o[i]
    ins(&mut v, 62, &[38, 37]); // store o[i]
    ins(&mut v, 253, &[]); // OpReturn
    ins(&mut v, 56, &[]); // OpFunctionEnd
    v
}

/// Passe de réduction f32 `o[gx] = a[gx] + a[gx+HALF]` pour
/// `gx < HALF` — miroir de `spv3::reduce`, éléments 4 octets.
pub fn reduce_f32(half: u32, n: u32) -> Vec<u32> {
    let mut v = vec![0x0723_0203, 0x0001_0000, 0, 90, 0];
    ins(&mut v, 17, &[1]); // OpCapability Shader
    ins(&mut v, 14, &[0, 1]); // MemoryModel Logical GLSL450
    let mut e = vec![5, 1];
    e.extend_from_slice(&sw("main"));
    e.push(3);
    ins(&mut v, 15, &e);
    ins(&mut v, 16, &[1, 17, 64, 1, 1]); // LocalSize 64,1,1
    ins(&mut v, 71, &[3, 11, 28]); // gid BuiltIn GlobalInvocationId
    ins(&mut v, 71, &[10, 5, 4]); // rtarr ArrayStride 4
    ins(&mut v, 71, &[11, 3]); // st BufferBlock
    ins(&mut v, 72, &[11, 0, 0, 0]); // MemberDecorate st.0 Offset 0
    ins(&mut v, 71, &[20, 34, 0]); // varA set 0
    ins(&mut v, 71, &[20, 33, 0]); // varA binding 0
    ins(&mut v, 71, &[21, 34, 0]); // varB set 0 (dummy)
    ins(&mut v, 71, &[21, 33, 1]); // varB binding 1
    ins(&mut v, 71, &[22, 34, 0]); // varO set 0
    ins(&mut v, 71, &[22, 33, 2]); // varO binding 2
    ins(&mut v, 19, &[2]); // %2 void
    ins(&mut v, 33, &[4, 2]); // %4 fn(void)
    ins(&mut v, 21, &[5, 32, 0]); // %5 u32
    ins(&mut v, 23, &[6, 5, 3]); // %6 vec3u
    ins(&mut v, 32, &[7, 1, 6]); // %7 *in vec3u
    ins(&mut v, 59, &[7, 3, 1]); // %3 gid
    ins(&mut v, 22, &[8, 32]); // %8 f32
    ins(&mut v, 16, &[9, 3]); // %9 bool
    ins(&mut v, 29, &[10, 8]); // %10 rtarr f32
    ins(&mut v, 30, &[11, 10]); // %11 struct{rtarr}
    ins(&mut v, 32, &[12, 2, 11]); // %12 *st Uniform
    ins(&mut v, 59, &[12, 20, 2]); // %20 varA
    ins(&mut v, 59, &[12, 21, 2]); // %21 varB (dummy)
    ins(&mut v, 59, &[12, 22, 2]); // %22 varO
    ins(&mut v, 32, &[13, 2, 8]); // %13 *f32 Uniform
    ins(&mut v, 32, &[14, 1, 5]); // %14 *u32 Input
    ins(&mut v, 43, &[5, 15, 0]); // %15 u32 0
    ins(&mut v, 43, &[5, 17, half]); // %17 u32 HALF
    ins(&mut v, 43, &[5, 18, n]); // %18 u32 N
    ins(&mut v, 43, &[8, 40, 0]); // %40 f32 0.0
    ins(&mut v, 54, &[2, 1, 0, 4]); // OpFunction %1
    ins(&mut v, 248, &[30]); // %30 entry
    ins(&mut v, 61, &[6, 31, 3]); // %31 = load gid
    ins(&mut v, 81, &[5, 32, 31, 0]); // %32 gx = gid.x
    ins(&mut v, 176, &[9, 44, 32, 17]); // %44 = gx < HALF
    ins(&mut v, 247, &[70, 0]); // SelectionMerge %70
    ins(&mut v, 250, &[44, 45, 70]); // cond %44 → %45 : %70
    ins(&mut v, 248, &[45]); // %45 valide
    ins(&mut v, 128, &[5, 46, 32, 17]); // %46 i2 = gx + HALF
    ins(&mut v, 176, &[9, 47, 46, 18]); // %47 = i2 < N
    ins(&mut v, 169, &[5, 48, 47, 46, 15]); // %48 ix = i2<N ? i2 : 0
    ins(&mut v, 65, &[13, 49, 20, 15, 32]); // %49 = &a[gx]
    ins(&mut v, 61, &[8, 50, 49]); // %50 = a[gx]
    ins(&mut v, 65, &[13, 51, 20, 15, 48]); // %51 = &a[ix]
    ins(&mut v, 61, &[8, 52, 51]); // %52 = a[ix]
    ins(&mut v, 169, &[8, 53, 47, 52, 40]); // %53 = i2<N ? v : 0f32
    ins(&mut v, 129, &[8, 54, 50, 53]); // %54 = a[gx] + v2
    ins(&mut v, 65, &[13, 55, 22, 15, 32]); // %55 = &o[gx]
    ins(&mut v, 62, &[55, 54]); // store o[gx]
    ins(&mut v, 248, &[70]); // %70 merge
    ins(&mut v, 253, &[]); // OpReturn
    ins(&mut v, 56, &[]); // OpFunctionEnd
    v
}
