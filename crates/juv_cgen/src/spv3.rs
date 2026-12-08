//! SPIR-V réduction `o[gx] = a[gx] + a[gx+HALF]` pour `gx < HALF`
//! (une passe d'un arbre de somme — le host enchaîne les passes en
//! ping-pong jusqu'à `n == 1`). `HALF` et `N` sont **cuits en
//! OpConstant** par passe (module régénéré — même patron que
//! `spv2::matmul`). `gx+HALF ≥ N` → `OpSelect` index 0 + neutre 0.0
//! (aucune lecture hors bornes). Binding 1 déclaré mais inutilisé
//! (`vkr::pipe_run` lie 3 descripteurs — `b` = dummy).
//! `local_size_x = 64`, garde `gx < HALF`.

use super::spv::{ins, sw};

/// Module complet (mots u32) pour une passe `n → half`.
pub fn reduce(half: u32, n: u32) -> Vec<u32> {
    let mut v = vec![0x0723_0203, 0x0001_0000, 0, 90, 0];
    ins(&mut v, 17, &[1]); // OpCapability Shader
    ins(&mut v, 17, &[10]); // OpCapability Float64
    ins(&mut v, 14, &[0, 1]); // MemoryModel Logical GLSL450
    let mut e = vec![5, 1];
    e.extend_from_slice(&sw("main"));
    e.push(3);
    ins(&mut v, 15, &e); // OpEntryPoint GLCompute %1 "main" %3
    ins(&mut v, 16, &[1, 17, 64, 1, 1]); // LocalSize 64,1,1
    ins(&mut v, 71, &[3, 11, 28]); // gid BuiltIn GlobalInvocationId
    ins(&mut v, 71, &[10, 5, 8]); // rtarr ArrayStride 8
    ins(&mut v, 71, &[11, 3]); // st BufferBlock
    ins(&mut v, 72, &[11, 0, 0, 0]); // MemberDecorate st.0 Offset 0
    ins(&mut v, 71, &[20, 34, 0]); // varA DescriptorSet 0
    ins(&mut v, 71, &[20, 33, 0]); // varA Binding 0
    ins(&mut v, 71, &[21, 34, 0]); // varB DescriptorSet 0 (dummy)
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
    ins(&mut v, 16, &[9, 3]); // %9 bool
    ins(&mut v, 29, &[10, 8]); // %10 rtarr f64
    ins(&mut v, 30, &[11, 10]); // %11 struct{rtarr}
    ins(&mut v, 32, &[12, 2, 11]); // %12 *st Uniform
    ins(&mut v, 59, &[12, 20, 2]); // %20 varA
    ins(&mut v, 59, &[12, 21, 2]); // %21 varB (dummy)
    ins(&mut v, 59, &[12, 22, 2]); // %22 varO
    ins(&mut v, 32, &[13, 2, 8]); // %13 *f64 Uniform
    ins(&mut v, 32, &[14, 1, 5]); // %14 *u32 Input
    ins(&mut v, 43, &[5, 15, 0]); // %15 u32 0
    ins(&mut v, 43, &[5, 17, half]); // %17 u32 HALF
    ins(&mut v, 43, &[5, 18, n]); // %18 u32 N
    ins(&mut v, 43, &[8, 40, 0, 0]); // %40 f64 0.0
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
    ins(&mut v, 169, &[8, 53, 47, 52, 40]); // %53 = i2<N ? v : 0.0
    ins(&mut v, 129, &[8, 54, 50, 53]); // %54 = a[gx] + v2
    ins(&mut v, 65, &[13, 55, 22, 15, 32]); // %55 = &o[gx]
    ins(&mut v, 62, &[55, 54]); // store o[gx]
    ins(&mut v, 248, &[70]); // %70 merge
    ins(&mut v, 253, &[]); // OpReturn
    ins(&mut v, 56, &[]); // OpFunctionEnd
    v
}

#[cfg(test)]
mod tests {
    use super::reduce;

    /// Magic, fin exacte du flux, bound > max id, 1 SelectionMerge,
    /// labels [30, 45, 70], 2 OpSelect (index + neutre).
    #[test]
    fn module_well_formed() {
        let w = reduce(3, 5);
        assert_eq!(w[0], 0x0723_0203);
        let bound = w[3];
        let (mut i, mut merges, mut sels) = (5, 0, 0);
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
            if op == 169 {
                sels += 1;
            }
            i += wc;
        }
        assert_eq!(i, w.len(), "fin exacte du flux");
        assert_eq!(labels, [30, 45, 70]);
        assert_eq!(merges, 1); // SelectionMerge seul (pas de boucle)
        assert_eq!(sels, 2); // index sûr + neutre
        assert!(bound > 70, "bound {bound} > max id");
    }
}
