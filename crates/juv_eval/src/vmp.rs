//! Peephole de la VM (`vmc.rs`) — `fuse` + motifs : `Load/Push/Bin`
//! → `SBinK`, `Load/Load/Bin` → `SBin2`, `SBin*+JmpIfF` → `CmpJ*`,
//! `SBin*+Store` → `SBin*St`. La fusion va à la DERNIÈRE position
//! du motif (`Nop` comble).
//!
//! Règle d'or : aucune cible de saut ne doit tomber en milieu de
//! fenêtre — sauter en plein motif exécuterait l'instr fusionnée
//! au lieu du suffixe original (corruption silencieuse).

use crate::value::Value;
use crate::vm::Instr;
use crate::vmc::C;

/// Fusionne les motifs de `w` instrs. `tgts` = cibles de sauts :
/// fenêtre refusée si une cible tombe dans `k+1..k+w` (le début
/// `k` reste permis — glisser via `Nop` = exécuter le motif entier).
fn fuse(
    ops: &mut [Instr],
    w: usize,
    tgts: &std::collections::HashSet<usize>,
    f: impl Fn(&[Instr]) -> Option<Instr>,
) {
    let mut k = 0usize;
    while k + w <= ops.len() {
        let hit = (k + 1..k + w).any(|p| tgts.contains(&p));
        match if hit { None } else { f(&ops[k..k + w]) } {
            Some(i) => {
                for j in k..k + w - 1 {
                    ops[j] = Instr::Nop;
                }
                ops[k + w - 1] = i;
                k += w;
            }
            None => k += 1,
        }
    }
}

impl C {
    /// Peephole, 2 passes de `fuse`.
    pub(crate) fn peephole(ops: &mut [Instr]) {
        // Cibles de tous les sauts (Jmp*/Next*) : interdites en
        // milieu de fenêtre — une instr ciblée ne peut être absorbée.
        let mut tgts = std::collections::HashSet::new();
        for op in ops.iter() {
            match op {
                Instr::Jmp(t) | Instr::JmpIfF(t)
                | Instr::Next(_, t) | Instr::NextG(_, t) => {
                    tgts.insert(*t as usize);
                }
                _ => {}
            }
        }
        // `Load/Push/Bin` → SBinK ; `Load/Load/Bin` → SBin2.
        fuse(ops, 3, &tgts, |w| match w {
            [Instr::Load(s), Instr::Push(Value::Int(v)), Instr::Bin(op)] => Some(Instr::SBinK(*s, *v, *op)),
            [Instr::Load(a), Instr::Load(b), Instr::Bin(op)] => Some(Instr::SBin2(*a, *b, *op)),
            _ => None,
        });
        // `SBin*+JmpIfF` → CmpJ* (cond de boucle en 1 dispatch) ;
        // `SBin*+Store` → SBin*St (`s += i`, `i += 1`).
        use Instr as I;
        fuse(ops, 2, &tgts, |w| match w {
            [I::SBin2(a, b, o), I::JmpIfF(t)] => Some(I::CmpJ(*a, *b, *o, *t)),
            [I::SBinK(a, v, o), I::JmpIfF(t)] => Some(I::CmpJK(*a, *v, *o, *t)),
            [I::SBin2(a, b, o), I::Store(d)] => Some(I::SBin2St(*a, *b, *o, *d)),
            [I::SBinK(a, v, o), I::Store(d)] => Some(I::SBinKSt(*a, *v, *o, *d)),
            _ => None,
        });
    }
}
