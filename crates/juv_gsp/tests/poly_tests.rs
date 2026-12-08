//! IR polyédrique (M8) : extraction de nids `for i in range`,
//! bornes affines, refs `A[i][j]`, vecteurs de distance.

use juv_gsp::{lower_module, poly_analyze, Graph};
use juv_syntax::parse_source;

fn nests(src: &str) -> (Vec<juv_gsp::Nest>, Vec<juv_gsp::Dep>) {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    poly_analyze(&g, root)
}

#[test]
fn matmul_nest() {
    let (ns, _) = nests(
        "for i in range(n):\n    for j in range(n):\n        for k in range(n):\n            C[i][j] = C[i][j] + A[i][k] * B[k][j]\n",
    );
    assert_eq!(ns.len(), 1);
    let (i, j, k) = (&ns[0], &ns[0].inner[0], &ns[0].inner[0].inner[0]);
    assert_eq!((i.var.as_str(), j.var.as_str(), k.var.as_str()), ("i", "j", "k"));
    // Borne [0, n) : lo const, hi = paramètre symbolique n.
    let b = i.bound.as_ref().unwrap();
    assert_eq!((b.lo.c, b.hi.t.as_slice(), b.step), (0, &[("n".to_string(), 1)][..], 1));
    // Refs du nid k : chaînes aplaties, une ref par accès.
    let arrs: Vec<_> = k.refs.iter().map(|r| (r.arr.as_str(), r.write, r.subs.len())).collect();
    assert_eq!(
        arrs,
        [("C", true, 2), ("C", false, 2), ("A", false, 2), ("B", false, 2)]
    );
}

#[test]
fn fib_distance_vectors() {
    let (_, deps) = nests("for t in range(2, 10):\n    f[t] = f[t - 1] + f[t - 2]\n");
    let flow: Vec<_> = deps.iter().filter(|d| d.kind == "W→R").collect();
    let mut ds: Vec<i64> = flow.iter().map(|d| d.dist.clone().unwrap()[0]).collect();
    ds.sort_unstable();
    assert_eq!(ds, [-2, -1]); // lit t-2 et t-1
}

#[test]
fn non_affine_bound_reported() {
    let (ns, _) = nests("for i in range(f(x)):\n    a[i] = 0\n");
    assert_eq!(ns.len(), 1);
    assert!(ns[0].bound.is_none()); // borne non affine → partiel
}

#[test]
fn scalar_writes_ignored() {
    // `x = …` n'est pas une ref tableau ; `for x in l` non-range.
    let (ns, deps) = nests("for x in l:\n    s = s + x\n");
    assert_eq!(ns.len(), 1);
    assert!(ns[0].bound.is_none() && ns[0].refs.is_empty() && deps.is_empty());
}

#[test]
fn step_and_lo() {
    let (ns, _) = nests("for i in range(1, n, 2):\n    a[i] = i\n");
    let b = ns[0].bound.as_ref().unwrap();
    assert_eq!((b.lo.c, b.step), (1, 2));
}

#[test]
fn bound_over_outer_var() {
    // `for j in range(i)` : borne affine sur la var englobante.
    let (ns, _) = nests("for i in range(n):\n    for j in range(i):\n        a[j] = i\n");
    let b = ns[0].inner[0].bound.as_ref().unwrap();
    assert_eq!(b.hi.t.as_slice(), &[("i".to_string(), 1)][..]);
}
