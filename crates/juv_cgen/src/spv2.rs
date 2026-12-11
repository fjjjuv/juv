//! SPIR-V matmul `o[i*N+j] = Σ_k a[i*K+k]·b[k*N+j]` — one invocation
//! per output cell, `local_size_x = 64`, dims `N,K,MN=M*N`
//! **baked into OpConstant** (module regenerated per call — no
//! push-constants). Structured loop: header phi(k,acc) →
//! LoopMerge, corps (2 loads + FMul/FAdd), continue k+1. `gx ≥ MN`
//! exits without touching the buffer.

use super::spv::{ins, sw};

/// Module complet (mots u32). `n`=N colonnes de b, `k`=K commun,
/// `mn`=M*N cases de sortie.
pub fn matmul(n: u32, k: u32, mn: u32) -> Vec<u32> {
    let mut v = vec![0x0723_0203, 0x0001_0000, 0, 80, 0];
    ins(&mut v, 17, &[1]); // OpCapability Shader
    ins(&mut v, 17, &[10]); // OpCapability Float64
    ins(&mut v, 14, &[0, 1]); // MemoryModel Logical GLSL450
    let mut e = vec![5, 1];
    e.extend_from_slice(&sw("main"));
    e.push(3);
    ins(&mut v, 15, &e); // OpEntryPoint GLCompute %1 "main" %3
    ins(&mut v, 16, &[1, 17, 64, 1, 1]); // LocalSize 64,1,1
    ins(&mut v, 71, &[3, 11, 28]); // Decorate gid BuiltIn GlobalInvocationId
    ins(&mut v, 71, &[10, 5, 8]); // rtarr ArrayStride 8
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
    ins(&mut v, 22, &[8, 64]); // %8 f64
    ins(&mut v, 29, &[10, 8]); // %10 rtarr f64
    ins(&mut v, 30, &[11, 10]); // %11 struct{rtarr}
    ins(&mut v, 32, &[12, 2, 11]); // %12 *st Uniform
    ins(&mut v, 59, &[12, 20, 2]); // %20 varA
    ins(&mut v, 59, &[12, 21, 2]); // %21 varB
    ins(&mut v, 59, &[12, 22, 2]); // %22 varO
    ins(&mut v, 32, &[13, 2, 8]); // %13 *f64 Uniform
    ins(&mut v, 32, &[14, 1, 5]); // %14 *u32 Input
    ins(&mut v, 43, &[5, 15, 0]); // %15 u32 0
    ins(&mut v, 43, &[5, 16, 1]); // %16 u32 1
    ins(&mut v, 43, &[5, 17, n]); // %17 u32 N
    ins(&mut v, 43, &[5, 18, k]); // %18 u32 K
    ins(&mut v, 43, &[5, 19, mn]); // %19 u32 MN
    ins(&mut v, 43, &[8, 40, 0, 0]); // %40 f64 0.0
    ins(&mut v, 54, &[2, 1, 0, 4]); // OpFunction %1
    ins(&mut v, 248, &[30]); // %30 entry
    ins(&mut v, 61, &[6, 31, 3]); // %31 = load gid
    ins(&mut v, 81, &[5, 32, 31, 0]); // %32 gx = gid.x
    ins(&mut v, 176, &[5, 44, 32, 19]); // %44 = gx < MN
    ins(&mut v, 247, &[70, 0]); // SelectionMerge %70
    ins(&mut v, 250, &[44, 45, 70]); // cond %44 → %45 : %70
    ins(&mut v, 248, &[45]); // %45 valide
    ins(&mut v, 134, &[5, 46, 32, 17]); // %46 i = gx / N
    ins(&mut v, 137, &[5, 47, 32, 17]); // %47 j = gx % N
    ins(&mut v, 132, &[5, 48, 46, 18]); // %48 ib = i*K
    ins(&mut v, 249, &[50]); // → hdr
    ins(&mut v, 248, &[50]); // %50 hdr boucle
    ins(&mut v, 245, &[5, 51, 15, 45, 61, 60]); // %51 k = phi(0|%45, %61|%60)
    ins(&mut v, 245, &[8, 52, 40, 45, 62, 60]); // %52 acc = phi(0.0|%45, %62|%60)
    ins(&mut v, 176, &[5, 53, 51, 18]); // %53 = k < K
    ins(&mut v, 246, &[65, 60, 0]); // LoopMerge %65 cont %60
    ins(&mut v, 250, &[53, 55, 65]); // cond %53 → %55 : %65
    ins(&mut v, 248, &[55]); // %55 corps
    ins(&mut v, 128, &[5, 56, 48, 51]); // %56 = i*K + k
    ins(&mut v, 65, &[13, 57, 20, 15, 56]); // %57 = &a[i*K+k]
    ins(&mut v, 61, &[8, 58, 57]); // %58 = a[…]
    ins(&mut v, 132, &[5, 63, 51, 17]); // %63 = k*N
    ins(&mut v, 128, &[5, 64, 63, 47]); // %64 = k*N + j
    ins(&mut v, 65, &[13, 66, 21, 15, 64]); // %66 = &b[k*N+j]
    ins(&mut v, 61, &[8, 67, 66]); // %67 = b[…]
    ins(&mut v, 133, &[8, 68, 58, 67]); // %68 = a·b
    ins(&mut v, 129, &[8, 62, 52, 68]); // %62 acc1 = acc + a·b
    ins(&mut v, 249, &[60]); // → cont
    ins(&mut v, 248, &[60]); // %60 continue
    ins(&mut v, 128, &[5, 61, 51, 16]); // %61 = k + 1
    ins(&mut v, 249, &[50]); // → hdr
    ins(&mut v, 248, &[65]); // %65 sortie boucle
    ins(&mut v, 65, &[13, 69, 22, 15, 32]); // %69 = &o[gx]
    ins(&mut v, 62, &[69, 52]); // store o[gx] = acc
    ins(&mut v, 249, &[70]); // → fin
    ins(&mut v, 248, &[70]); // %70 merge selection
    ins(&mut v, 253, &[]); // OpReturn
    ins(&mut v, 56, &[]); // OpFunctionEnd
    v
}

#[cfg(test)]
mod tests {
    use super::matmul;

    /// Module integrity without device: magic, bound > max id,
    /// each instruction word has a word-count consistent with
    /// the exact end of the stream, 2 expected merge labels,
    /// phi/return present.
    #[test]
    fn module_well_formed() {
        let w = matmul(3, 4, 6);
        assert_eq!(w[0], 0x0723_0203);
        let bound = w[3];
        let (mut i, mut merges, mut phis) = (5, 0, 0);
        let mut labels = Vec::new();
        while i < w.len() {
            let (op, wc) = ((w[i] & 0xffff) as u16, (w[i] >> 16) as usize);
            assert!(wc > 0 && i + wc <= w.len(), "ins@{i} op {op} wc {wc}");
            if op == 248 {
                labels.push(w[i + 1]);
            }
            if op == 246 || op == 247 {
                merges += 1;
            }
            if op == 245 {
                phis += 1;
            }
            i += wc;
        }
        assert_eq!(i, w.len(), "exact end of stream");
        // %30 entry, %45, %50, %55, %60, %65, %70 = 7 labels.
        assert_eq!(labels, [30, 45, 50, 55, 60, 65, 70]);
        assert_eq!(merges, 2); // SelectionMerge + LoopMerge
        assert_eq!(phis, 2); // k, acc
        assert!(bound > 70, "bound {bound} > max id");
    }
}
