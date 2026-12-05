//! Réécriture du GSP — première pierre des e-classes (D5) :
//! `optimize(g)` reconstruit le graphe en appliquant des règles
//! **sûres** bottom-up (les enfants sont déjà simplifiés).
//!
//! ⚠️ Juv est dynamiquement typé : `x + 0 → x` serait FAUX (`"a" + 0`
//! est une erreur runtime ; `l * 1` ≠ `l` en identité). On ne plie que
//! les opérandes **littéraux** et les conditions constantes — mêmes
//! valeurs, mêmes types, mêmes effets : sémantique strictement égale.

use crate::children::map_children;
use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

/// Reconstruit le graphe : pliage constant + saturation d'égalité
/// (e-classes → extraction canonique).
pub fn optimize(g: &Graph) -> Graph {
    let folded = fold(g);
    crate::egraph::EClasses::saturate(&folded).rebuild(&folded)
}

/// Passe 1 : pliage bottom-up des littéraux et conditions constantes.
pub fn fold(g: &Graph) -> Graph {
    let mut out = Graph::new();
    let mut map = vec![0u32; g.len()];
    for i in 0..g.len() {
        let node = g.get(i as NodeId);
        let kind = map_children(&node.kind, &mut |c| map[c as usize]);
        let kind = simplify(kind, &mut out);
        map[i] = out.intern(kind, node.line);
    }
    out.root = g.root.map(|r| map[r as usize]);
    out
}

/// Règles locales sur un nœud déjà remappé. Peut interner de nouveaux
/// nœuds (littéraux produits par le pliage).
fn simplify(kind: NodeKind, g: &mut Graph) -> NodeKind {
    use NodeKind::*;
    match kind {
        // `-lit` → lit ; `not true` → false
        Unary { op: 0, operand } => match g.kind(operand) {
            Int(v) => Int(-*v),
            Float(b) => Float((-f64::from_bits(*b)).to_bits()),
            _ => Unary { op: 0, operand },
        },
        Unary { op: 1, operand } => match g.kind(operand) {
            Bool(b) => Bool(!*b),
            _ => Unary { op: 1, operand },
        },
        Binary { op, lhs, rhs } => fold_binary(g, op, lhs, rhs),
        // `x if true else y` → x — le nœud DEVIENT la branche (internée)
        Ternary { cond, then, else_ } => match g.kind(cond) {
            Bool(true) => g.kind(then).clone(),
            Bool(false) => g.kind(else_).clone(),
            _ => Ternary { cond, then, else_ },
        },
        // `if cond: ...` — bras false supprimés, true absorbe le reste
        If { arms, else_ } => simplify_if(arms, else_, g),
        // `while false:` → corps jamais exécuté → pass
        While { cond, body: _, else_ } if matches!(g.kind(cond), Bool(false)) => {
            if else_.is_empty() { Pass } else { Seq { body: else_ } }
        }
        // `for x in []` → rien (else éventuel)
        For { iter, else_, .. } if matches!(g.kind(iter), List(xs) if xs.is_empty()) => {
            if else_.is_empty() { Pass } else { Seq { body: else_ } }
        }
        other => other,
    }
}

/// `If` avec bras de conditions constantes :
/// `if false` → bras mort supprimé ; premier `if/elif true` absorbe la
/// fin de la chaîne (devient le else_ — ou le corps si i==0).
fn simplify_if(arms: Vec<NodeId>, mut else_: Vec<NodeId>, g: &mut Graph) -> NodeKind {
    use NodeKind::*;
    let mut kept = Vec::new();
    for a in &arms {
        if let Arm { cond, body } = g.kind(*a).clone() {
            match g.kind(cond) {
                Bool(false) => continue, // bras mort
                Bool(true) => {
                    // `elif true:` absorbe la fin de chaîne (et les
                    // bras suivants sont morts) — non poussé dans kept
                    else_ = body;
                    break;
                }
                _ => {}
            }
        }
        kept.push(*a);
    }
    if kept.is_empty() {
        if else_.is_empty() { Pass } else { Seq { body: else_ } }
    } else {
        If { arms: kept, else_ }
    }
}

/// Pliage arithmétique/comparaison sur littéraux.
fn fold_binary(g: &Graph, op: u8, lhs: NodeId, rhs: NodeId) -> NodeKind {
    use NodeKind::*;
    // op : 0=+ 1=- 2=* 3=/ 4=% 5= 6=≠ 7< 8> 9≤ 10≥ 13=** 14=//
    let (lk, rk) = (g.kind(lhs), g.kind(rhs));
    if let (Int(a), Int(b)) = (lk, rk) {
        let (a, b) = (*a, *b);
        let v = match op {
            0 => a.checked_add(b).map(Int),
            1 => a.checked_sub(b).map(Int),
            2 => a.checked_mul(b).map(Int),
            3 if b != 0 => Some(Float(((a as f64) / (b as f64)).to_bits())),
            4 if b != 0 => Some(Int(a % b)),
            13 => (b as u32 <= 63 && b >= 0).then(|| a.checked_pow(b as u32)).flatten().map(Int),
            14 if b != 0 => Some(Int(a.div_euclid(b))),
            _ => None,
        };
        if let Some(k) = v {
            return k;
        }
        let c = match op {
            5 => Some(a == b),
            6 => Some(a != b),
            7 => Some(a < b),
            8 => Some(a > b),
            9 => Some(a <= b),
            10 => Some(a >= b),
            _ => None,
        };
        if let Some(c) = c {
            return Bool(c);
        }
    }
    // "a" + "b" → concat littérale (petite seulement)
    if op == 0 {
        if let (Str(a), Str(b)) = (lk, rk) {
            if a.len() + b.len() <= 256 {
                return Str(format!("{a}{b}"));
            }
        }
    }
    Binary { op, lhs, rhs }
}
